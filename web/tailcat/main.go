// Snowfear's Web Worker. Tailcat owns the encrypted connections and Rust
// speaks the same game protocol over their TCP streams as on desktop.
package main

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"io"
	"log"
	"net"
	"syscall/js"
	"time"

	"github.com/tailscale/tailcat"
)

var (
	relayMap string
	invite   *tailcat.PrivateKey // clipboard identity for this page only
	closed   = errors.New("closed")
)

// The worker handles one message at a time. A read, write or dial can be
// outstanding while the player hangs up, so cancel those by socket number.
type socket struct {
	ctx         context.Context
	cancel      context.CancelFunc
	opened      chan struct{}
	server      *tailcat.Server
	game, board net.Listener
	client      *tailcat.Client
	conn        net.Conn
}

var sockets = map[int]*socket{}

func main() {
	log.SetOutput(io.Discard)
	js.Global().Set("onmessage", js.FuncOf(func(_ js.Value, args []js.Value) any {
		msg := args[0].Get("data")
		request, op, id := msg.Index(0), msg.Index(1).String(), msg.Index(2).Int()
		data := msg.Index(3)
		relayMap = msg.Index(4).String()
		s := sockets[id]
		switch op {
		case "host", "dial", "accept":
			ctx, cancel := context.WithCancel(context.Background())
			s = &socket{ctx: ctx, cancel: cancel, opened: make(chan struct{})}
			sockets[id] = s
		case "close":
			delete(sockets, id)
			if s != nil {
				s.cancel()
			}
		}
		go func() {
			var result any
			var err error
			switch op {
			case "close":
				if s != nil {
					// Keep the browser's crew lock until the relay has disconnected.
					<-s.opened
					s.close()
				}
			case "host", "dial", "accept":
				result, err = s.run(op, data)
				close(s.opened)
			default:
				result, err = s.run(op, data)
			}
			// Never send Tailcat errors (which can contain an invite) to the page.
			js.Global().Call("postMessage", []any{request, result, err == nil})
		}()
		return nil
	}))
	js.Global().Call("postMessage", "ready")
	select {}
}

func (s *socket) close() {
	if s.conn != nil {
		s.conn.Close()
	}
	ctx, cancel := context.WithTimeout(context.Background(), 200*time.Millisecond)
	defer cancel()
	if s.client != nil {
		s.client.DrainTCP(ctx)
		s.client.Close()
	}
	if s.server != nil {
		s.server.DrainTCP(ctx)
		s.server.Close()
	}
}

func parse(code string) (tailcat.ConnInfo, error) {
	info, err := tailcat.ParseAddr(tailcat.Addr(code))
	// Only allow map-based invites. A pasted address cannot select an
	// arbitrary WebSocket destination or disable the shared secret.
	if err != nil || info.RegionID <= 0 || len(info.Region) != 0 || info.Hybrid ||
		info.ServerPublic.IsZero() || info.ServerDiscoPublic.IsZero() || info.PresharedKey.IsZero() {
		return info, errors.New("invalid invitation")
	}
	return info, nil
}

func identity(parent context.Context) (*tailcat.PrivateKey, error) {
	key := tailcat.NewPrivateKey()
	key.Public.RegionID = -1
	info := key.Public
	ctx, cancel := context.WithTimeout(parent, 15*time.Second)
	defer cancel()
	err := info.Expand(ctx, tailcat.ExpandForServer, tailcat.DERPMapURL(relayMap))
	if err != nil {
		return nil, err
	}
	key.Public.RegionID = info.Region[0].RegionID
	return key, nil
}

type book struct {
	Key     *tailcat.PrivateKey
	Mine    string
	Friends []string
}

func load(data string) (book, error) {
	var b book
	if json.Unmarshal([]byte(data), &b) != nil || b.Key == nil || b.Key.Private.IsZero() ||
		b.Key.Public.ServerPublic.NodePublic != b.Key.Private.Public() ||
		len(b.Key.Public.Region) != 0 || string(b.Key.Public.Addr()) != b.Mine {
		return book{}, errors.New("invalid identity")
	}
	_, err := parse(b.Mine)
	return b, err
}

func (s *socket) host(data string) (any, error) {
	var key *tailcat.PrivateKey
	server := &tailcat.Server{DERPMapURL: relayMap}
	if data == "" {
		if invite == nil {
			k, err := identity(s.ctx)
			if err != nil {
				return nil, err
			}
			if s.ctx.Err() != nil {
				return nil, closed
			}
			if invite == nil {
				invite = k
			}
		}
		key = invite
	} else {
		b, err := load(data)
		if err != nil {
			return nil, err
		}
		key = b.Key
		var allow tailcat.KeySet
		for _, friend := range b.Friends {
			info, err := parse(friend)
			if err != nil {
				return nil, err
			}
			allow.Add(info.ServerPublic.NodePublic)
		}
		server.AllowClient = allow.Contains
	}
	server.Key, server.PresharedKey, server.RegionID = key.Private, key.Public.PresharedKey, key.Public.RegionID
	ctx, cancel := context.WithTimeout(s.ctx, 15*time.Second)
	defer cancel()
	game, err := server.Listen(ctx, "tcp", ":7")
	var board net.Listener
	if err == nil && data != "" {
		board, err = server.Listen(ctx, "tcp", ":8")
	}
	if err != nil || s.ctx.Err() != nil {
		server.Close()
		return nil, closed
	}
	s.server, s.game, s.board = server, game, board
	// TailcatAddr embeds the relay. Share the compact map-based address.
	return string(key.Public.Addr()), nil
}

func (s *socket) dial(data js.Value) (any, error) {
	code := data.Index(0).String()
	if _, err := parse(code); err != nil {
		return nil, err
	}
	client := &tailcat.Client{Server: tailcat.Addr(code), DERPMapURL: relayMap}
	if raw := data.Index(1).String(); raw != "" {
		b, err := load(raw)
		if err != nil {
			return nil, err
		}
		client.Key = b.Key.Private
	}
	// Ping internally stops after ten seconds. A host may still be reopening
	// the lobby. Rust owns the overall deadline and cancels on hang-up.
	for {
		_, err := client.Ping(s.ctx)
		if err == nil {
			break
		}
		if s.ctx.Err() != nil || !errors.Is(err, context.DeadlineExceeded) {
			client.Close()
			return nil, closed
		}
	}
	conn, err := client.DialTCPPort(s.ctx, uint16(data.Index(2).Int()))
	if err != nil || s.ctx.Err() != nil {
		client.Close()
		return nil, closed
	}
	s.client, s.conn = client, conn
	return nil, nil
}

func toJS(b []byte) js.Value {
	out := js.Global().Get("Uint8Array").New(len(b))
	js.CopyBytesToJS(out, b)
	return out
}

func fromJS(data js.Value) []byte {
	buf := make([]byte, data.Length())
	js.CopyBytesToGo(buf, data)
	return buf
}

// Run the latency probes on the worker so neither side waits for a paint.
// Rust supplies the wire values and decides what to tell mismatched players.
func (s *socket) handshake(data js.Value) (any, error) {
	hello := fromJS(data.Index(0))
	count := data.Index(1).Int()
	timeout := time.Duration(data.Index(2).Int()) * time.Millisecond
	ping, pong := byte(data.Index(3).Int()), byte(data.Index(4).Int())
	progress := make([]byte, data.Index(5).Int())
	guest := data.Length() == 7

	conn := s.conn
	if err := conn.SetDeadline(time.Now().Add(timeout)); err != nil {
		return nil, err
	}
	defer conn.SetDeadline(time.Time{})
	if _, err := conn.Write(hello); err != nil {
		return nil, err
	}
	other := make([]byte, len(hello))
	if _, err := io.ReadFull(conn, other); err != nil {
		return nil, err
	}
	// As in tunnel::decode, compare the tag and rules hash, skipping
	// four reserved bytes and the optional release version.
	if hello[0] != other[0] || !bytes.Equal(hello[5:13], other[5:13]) {
		return []any{toJS(other)}, nil
	}
	var longest time.Duration
	var reply [1]byte
	for i := 0; i < count; i++ {
		start := time.Now()
		if guest {
			if _, err := io.ReadFull(conn, reply[:]); err != nil || reply[0] != ping {
				return nil, closed
			}
			if _, err := conn.Write([]byte{pong}); err != nil {
				return nil, err
			}
		} else {
			if _, err := conn.Write([]byte{ping}); err != nil {
				return nil, err
			}
			if _, err := io.ReadFull(conn, reply[:]); err != nil || reply[0] != pong {
				return nil, closed
			}
			if i >= count/2 {
				longest = max(longest, time.Since(start))
			}
			time.Sleep(100 * time.Millisecond)
		}
	}
	if guest {
		if _, err := conn.Write(fromJS(data.Index(6))); err != nil {
			return nil, err
		}
	} else if _, err := io.ReadFull(conn, progress); err != nil {
		return nil, err
	}
	return []any{toJS(other), longest.Microseconds(), toJS(progress)}, nil
}

func (s *socket) run(op string, data js.Value) (any, error) {
	switch op {
	case "check":
		// Acknowledge the window after any replies already posted.
		return nil, nil
	case "identity":
		key, err := identity(context.Background())
		if err != nil {
			return nil, err
		}
		raw, err := json.Marshal(book{key, string(key.Public.Addr()), []string{}})
		return string(raw), err
	case "peer":
		info, err := parse(data.String())
		if err != nil {
			return nil, err
		}
		return info.ServerPublic.NodePublic.String(), nil
	case "host":
		return s.host(data.String())
	case "dial":
		return s.dial(data)
	case "accept":
		host := sockets[data.Index(0).Int()]
		if host == nil {
			return nil, closed
		}
		listener := host.game
		if data.Index(1).Int() == 8 {
			listener = host.board
		}
		conn, err := listener.Accept()
		if err != nil {
			return nil, err
		}
		if s.ctx.Err() != nil {
			conn.Close()
			return nil, closed
		}
		s.conn = conn
		return nil, nil
	}
	if s == nil || s.conn == nil {
		return nil, closed
	}
	switch op {
	case "handshake":
		return s.handshake(data)
	case "read":
		buf := make([]byte, 8192)
		n, err := s.conn.Read(buf)
		if n == 0 {
			return nil, err
		}
		return toJS(buf[:n]), nil
	case "write":
		return s.conn.Write(fromJS(data))
	}
	return nil, closed
}
