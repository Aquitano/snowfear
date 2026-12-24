# usage: shoot.sh <prefix>, reads "wait key" lines from /plan
export DISPLAY=:7 WGPU_BACKEND=vulkan XDG_RUNTIME_DIR=/tmp
Xvfb :7 -screen 0 1280x720x24 +extension GLX >/dev/null 2>&1 & sleep 1
/game >/shots/$1.log 2>&1 & G=$!
n=0
# Without a window manager nobody gives the window the keyboard.
W=$(timeout 30 xdotool search --sync --onlyvisible --name Snowfear | head -1)
xdotool windowfocus --sync "$W" mousemove 640 60
while read -r wait act arg; do
  sleep $wait
  kill -0 $G 2>/dev/null || { echo "GAME ENDED before step $n"; break; }
  case $act in
    key) xdotool key --delay 120 $arg;;
    down) xdotool keydown $arg;; up) xdotool keyup $arg;;
    move) xdotool mousemove ${arg/,/ };; click) xdotool mousemove ${arg/,/ } click 1;;
    shot) import -window root /shots/$1-$arg.png; n=$((n+1));;
  esac
done < /plan
kill -0 $G 2>/dev/null && echo "game still running at the end"; kill $G; tail -15 /shots/$1.log
