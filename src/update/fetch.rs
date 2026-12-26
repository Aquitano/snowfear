//! Asks for the newest version and loads it. Nothing counts that the owner of the key has not signed.

use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use bevy::log::{info, warn};
use reqwest::{Client, Response};
use ring::{
    digest::{SHA256, digest},
    signature::{ED25519, UnparsedPublicKey},
};
use serde::Deserialize;
use tokio::sync::oneshot;

use super::{
    File, Release, Version,
    place::{Place, Replaced},
};

const ADDRESS: &str =
    "https://github.com/Aquitano/snowfear-releases/releases/latest/download/latest.json";
/// The public half of the key, in 64 letters. The other half is a secret of the workflow. As long as
/// the file is empty nobody asks for anything.
const KEY: &str = include_str!("../../assets/update-key.txt");
const SYSTEM: &str = if cfg!(windows) {
    "windows"
} else if cfg!(target_os = "macos") {
    "mac"
} else {
    "linux"
};
/// It is a few lines. Whoever sends more is not our server.
const LONGEST_LETTER: u64 = 64 * 1024;
/// A line on which nothing comes for so long is dead.
const PATIENCE: Duration = Duration::from_secs(20);

/// What lies at the address. The signature is for the text as it stands, so nobody has to agree on how
/// to write it.
#[derive(Deserialize)]
struct Letter {
    signed: String,
    signature: String,
}

#[derive(Deserialize)]
struct Manifest {
    version: String,
    files: HashMap<String, File>,
}

/// Nobody hears of it if there is no answer.
pub fn ask() -> Option<oneshot::Receiver<Option<Release>>> {
    let (mine, key) = (Version::here()?, bytes_of(KEY.trim())?);
    if key.is_empty() {
        return None;
    }
    let (tell, answer) = oneshot::channel();
    in_background(async move {
        let found = match client(true, mine) {
            Ok(client) => newer(&client, ADDRESS, &key, mine).await,
            Err(why) => Err(why),
        };
        let found = found.unwrap_or_else(|why| {
            info!("No answer about newer versions: {why:#}");
            None
        });
        let _ = tell.send(found);
    });
    Some(answer)
}

/// Loads the new version and puts it in the place of this one. Ends early if nobody waits for it any more.
pub fn load(
    release: Release,
    loaded: Arc<AtomicU64>,
) -> oneshot::Receiver<Result<Replaced, String>> {
    let (mut tell, ended) = oneshot::channel();
    in_background(async move {
        let place =
            Place::here().map_err(|why| format!("The game does not know where it is: {why}."));
        let attempt = match place.and_then(Place::prepare) {
            Ok(attempt) => attempt,
            Err(why) => {
                let _ = tell.send(Err(why));
                return;
            }
        };
        let loads = async {
            let client = client(true, Version::here().context("not a release")?)?;
            download(&client, &release.file, &loaded).await
        };
        let zip = tokio::select! {
            zip = loads => zip,
            _ = tell.closed() => return,
        };
        let replaced = match zip {
            Ok(zip) => attempt.replace(&zip, release.version, || !tell.is_closed()),
            Err(why) => {
                warn!("The new version did not come: {why:#}");
                Err("The download broke off. You still have the old version.".into())
            }
        };
        let _ = tell.send(replaced);
    });
    ended
}

fn in_background(work: impl Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build();
        match runtime {
            Ok(runtime) => runtime.block_on(work),
            Err(why) => warn!("Nothing can be loaded: {why}"),
        }
    });
}

/// Says nothing about the player but which version they have.
fn client(is_strict: bool, mine: Version) -> Result<Client> {
    let client = Client::builder()
        .user_agent(format!("snowfear/{mine}"))
        .https_only(is_strict)
        .connect_timeout(PATIENCE)
        .read_timeout(PATIENCE);
    Ok(client.build()?)
}

/// The newest version, if it is newer than this one and there is one for this system.
async fn newer(
    client: &Client,
    address: &str,
    key: &[u8],
    mine: Version,
) -> Result<Option<Release>> {
    let answer = client.get(address).send().await?.error_for_status()?;
    let letter = read(answer, LONGEST_LETTER, &AtomicU64::new(0)).await?;
    let mut manifest = open(&letter, key)?;
    let version = Version::read(&manifest.version).context("not a version")?;
    let file = manifest.files.remove(SYSTEM);
    let file = file.filter(|_| version > mine);
    Ok(file.map(|file| Release { version, file }))
}

fn open(letter: &[u8], key: &[u8]) -> Result<Manifest> {
    let letter: Letter = serde_json::from_slice(letter)?;
    let signature = bytes_of(&letter.signature).context("not a signature")?;
    let is_ours =
        UnparsedPublicKey::new(&ED25519, key).verify(letter.signed.as_bytes(), &signature);
    ensure!(is_ours.is_ok(), "somebody else has signed this");
    Ok(serde_json::from_str(&letter.signed)?)
}

/// It stays in memory until all of it is here and is what was promised.
async fn download(client: &Client, file: &File, loaded: &AtomicU64) -> Result<Vec<u8>> {
    let answer = client.get(&file.address).send().await?;
    let zip = read(answer.error_for_status()?, file.size, loaded).await?;
    ensure!(zip.len() as u64 == file.size, "only {} bytes", zip.len());
    let sum = digest(&SHA256, &zip);
    let promised = bytes_of(&file.sha256).context("not a sum")?;
    ensure!(sum.as_ref() == promised, "the file is another one");
    Ok(zip)
}

async fn read(mut answer: Response, most: u64, loaded: &AtomicU64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(piece) = answer.chunk().await? {
        bytes.extend_from_slice(&piece);
        ensure!(bytes.len() as u64 <= most, "more than {most} bytes");
        loaded.store(bytes.len() as u64, Ordering::Relaxed);
    }
    Ok(bytes)
}

/// Two letters are one byte.
fn bytes_of(hex: &str) -> Option<Vec<u8>> {
    let pairs = hex.as_bytes().chunks(2);
    pairs
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).ok()?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    use std::process::Command;

    use ring::signature::{Ed25519KeyPair, KeyPair};
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
    };

    use super::*;

    const ZIP: &[u8] = b"as good as a zip";

    fn version(text: &str) -> Version {
        Version::read(text).unwrap()
    }

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    fn sign(text: &str, by: &Ed25519KeyPair) -> Vec<u8> {
        let signature = hex(by.sign(text.as_bytes()).as_ref());
        let letter = serde_json::json!({ "signed": text, "signature": signature });
        letter.to_string().into_bytes()
    }

    fn manifest(version: &str, address: &str, sum: &str) -> String {
        let file = serde_json::json!({ "address": address, "size": ZIP.len(), "sha256": sum });
        serde_json::json!({ "version": version, "build": "7", "files": { SYSTEM: file } })
            .to_string()
    }

    /// Answers everybody with this, and says what they have asked. It promises as many bytes as given,
    /// so with more than there are the line breaks in the middle.
    async fn serve(body: Vec<u8>, promised: usize) -> (String, oneshot::Receiver<String>) {
        let door = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}/latest.json", door.local_addr().unwrap());
        let (tell, asked) = oneshot::channel();
        tokio::spawn(async move {
            let (mut line, _) = door.accept().await.unwrap();
            let mut question = vec![0; 4096];
            let length = line.read(&mut question).await.unwrap();
            let _ = tell.send(String::from_utf8_lossy(&question[..length]).into_owned());
            let head = format!("HTTP/1.1 200 OK\r\ncontent-length: {promised}\r\n\r\n");
            line.write_all(head.as_bytes()).await.unwrap();
            line.write_all(&body).await.unwrap();
        });
        (address, asked)
    }

    async fn asks(letter: Vec<u8>, key: &Ed25519KeyPair, mine: &str) -> Result<Option<Release>> {
        let length = letter.len();
        let (address, _) = serve(letter, length).await;
        let mine = version(mine);
        let client = client(false, mine).unwrap();
        newer(&client, &address, key.public_key().as_ref(), mine).await
    }

    #[tokio::test]
    async fn only_what_is_signed_and_newer_is_offered() {
        let key = Ed25519KeyPair::from_seed_unchecked(&[1; 32]).unwrap();
        let other = Ed25519KeyPair::from_seed_unchecked(&[2; 32]).unwrap();
        let text = manifest("0.4.1", "https://localhost/x", "00");
        let found = asks(sign(&text, &key), &key, "0.4.0").await.unwrap();
        assert_eq!(found.unwrap().version, version("0.4.1"));
        for mine in ["0.4.1", "0.5.0"] {
            let found = asks(sign(&text, &key), &key, mine).await.unwrap();
            assert!(found.is_none(), "{mine} is as new");
        }
        assert!(asks(sign(&text, &other), &key, "0.4.0").await.is_err());
        // The right signature for another text.
        let changed = String::from_utf8(sign(&text, &key)).unwrap();
        let changed = changed.replace("0.4.1", "9.4.1").into_bytes();
        assert!(asks(changed, &key, "0.4.0").await.is_err());
        assert!(asks(b"<html>".to_vec(), &key, "0.4.0").await.is_err());
        let endless = vec![b' '; LONGEST_LETTER as usize + 1];
        assert!(asks(endless, &key, "0.4.0").await.is_err());
        // Nothing for this system.
        let text = text.replace(SYSTEM, "toaster");
        assert!(
            asks(sign(&text, &key), &key, "0.4.0")
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn only_the_promised_file_is_taken() {
        let good = hex(digest(&SHA256, ZIP).as_ref());
        let loads = async |body: &[u8], promised: usize, sum: &str| {
            let (address, asked) = serve(body.to_vec(), promised).await;
            let (size, sha256) = (ZIP.len() as u64, sum.into());
            let file = File {
                address,
                size,
                sha256,
            };
            let loaded = AtomicU64::new(0);
            let client = client(false, version("0.4.0")).unwrap();
            let zip = download(&client, &file, &loaded).await;
            (zip, loaded.into_inner(), asked.await.unwrap())
        };
        let (zip, loaded, asked) = loads(ZIP, ZIP.len(), &good).await;
        assert_eq!((zip.unwrap().as_slice(), loaded), (ZIP, ZIP.len() as u64));
        // Nothing about the player.
        let asked = asked.to_lowercase();
        let mut heads: Vec<_> = asked.lines().skip(1).filter(|it| !it.is_empty()).collect();
        heads.retain(|head| !head.starts_with("host: "));
        heads.sort();
        assert_eq!(heads, ["accept: */*", "user-agent: snowfear/0.4.0"]);

        let (zip, ..) = loads(ZIP, ZIP.len(), &hex(&[0; 32])).await;
        assert!(zip.unwrap_err().to_string().contains("another one"));
        let (zip, loaded, _) = loads(&ZIP[..5], ZIP.len(), &good).await;
        assert!(zip.is_err() && loaded <= 5, "the line broke");
        let (zip, ..) = loads(&ZIP[..5], 5, &good).await;
        assert!(zip.unwrap_err().to_string().contains("only 5 bytes"));
        let (zip, ..) = loads(&[ZIP, ZIP].concat(), 2 * ZIP.len(), &good).await;
        assert!(zip.unwrap_err().to_string().contains("more than"));
    }

    #[tokio::test]
    async fn without_a_safe_line_or_a_network_nothing_happens() {
        let key = Ed25519KeyPair::from_seed_unchecked(&[1; 32]).unwrap();
        let mine = version("0.4.0");
        let letter = sign(&manifest("0.4.1", "https://localhost/x", "00"), &key);
        let length = letter.len();
        let (address, mut asked) = serve(letter, length).await;
        let strict = client(true, mine).unwrap();
        let public = key.public_key().as_ref();
        assert!(newer(&strict, &address, public, mine).await.is_err());
        assert!(asked.try_recv().is_err(), "nobody has been asked");
        for address in ["https://127.0.0.1:1/", "https://nowhere.invalid/"] {
            assert!(newer(&strict, address, public, mine).await.is_err());
        }
    }

    /// The other half lives in a script of the workflow. It runs on Linux.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_game_reads_what_the_workflow_writes() {
        let folder = std::env::temp_dir().join(format!("snowfear-offer-{}", std::process::id()));
        let github = folder.join(".github");
        std::fs::create_dir_all(folder.join("assets")).unwrap();
        std::fs::create_dir_all(&github).unwrap();
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/offer.sh");
        std::fs::copy(script, github.join("offer.sh")).unwrap();
        for system in ["windows", "mac"] {
            std::fs::write(folder.join(format!("Snowfear-{system}.zip")), ZIP).unwrap();
        }
        let pem = Command::new("openssl")
            .args(["genpkey", "-algorithm", "ed25519"])
            .output();
        let pem = String::from_utf8(pem.unwrap().stdout).unwrap();
        let offer = |key: &str| {
            std::fs::write(folder.join("assets/update-key.txt"), key).unwrap();
            let mut offers = Command::new(github.join("offer.sh"));
            offers.args(["0.4.1", "18446744073709551615"]).arg(&folder);
            offers
                .arg("https://example.com/v0.4.1")
                .env("UPDATE_KEY", &pem);
            offers.output().unwrap().status.success()
        };
        assert!(!offer(&"0".repeat(64)), "the game has another key");
        // The command from docs/updates.md.
        std::fs::write(folder.join("key.pem"), &pem).unwrap();
        let public = "openssl pkey -in key.pem -pubout -outform DER | tail -c 32 | od -An -v -tx1 | tr -d ' \\n'";
        let public = Command::new("sh")
            .args(["-c", public])
            .current_dir(&folder)
            .output();
        let public = String::from_utf8(public.unwrap().stdout).unwrap();
        assert!(offer(&format!("{public}\n")));
        let letter = std::fs::read(folder.join("latest.json")).unwrap();
        let manifest = open(&letter, &bytes_of(&public).unwrap()).unwrap();
        assert_eq!(manifest.version, "0.4.1");
        let file = &manifest.files["mac"];
        assert_eq!(file.address, "https://example.com/v0.4.1/Snowfear-mac.zip");
        assert_eq!(file.size, ZIP.len() as u64);
        assert_eq!(
            bytes_of(&file.sha256).unwrap(),
            digest(&SHA256, ZIP).as_ref()
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
