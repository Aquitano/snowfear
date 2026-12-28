// Puts the WebAssembly, its loader and the page into one HTML file, so it also opens from disk.
const wasm = await Bun.file("target/web/snowfear.wasm").bytes();
const loader = await Bun.file("target/web/snowfear.js").text();
const page = await Bun.file("web/index.html").text();
const scene = await Bun.file("web/approach.svg").text();
const font = Buffer.from(await Bun.file("assets/fonts/Jersey10-Regular.ttf").bytes()).toString("base64");
const license = await Bun.file("assets/fonts/OFL.txt").text();
const icon = Buffer.from(await Bun.file("assets/icon.svg").bytes()).toString("base64");
const go = Bun.spawnSync(["go", "env", "GOROOT"]).stdout.toString().trim();
const runtime = await Bun.file(`${go}/lib/wasm/wasm_exec.js`).text();
const relayMap = Bun.env.SNOWFEAR_RELAYS || "https://tailcat.dev/derpmap.json";
const coop = (await Bun.file("web/coop.js").text())
  .replace("/*RUNTIME*/", () => JSON.stringify(runtime))
  .replace("/*RELAYS*/", () => JSON.stringify(relayMap));
const tailcat = await Bun.file("target/tailcat.wasm").bytes();
const game = Bun.gzipSync(wasm, { level: 9 });
const network = Bun.gzipSync(tailcat, { level: 9 });

const html = page
  .replace("/*ICON*/", () => icon)
  .replace("/*JERSEY*/", () => font)
  .replace("<!--SCENE-->", () => scene)
  .replace("/*OFL*/", () => license.replaceAll("<", "&lt;"))
  .replace("/*LOADER*/", () => loader.replaceAll("</script", "<\\/script"))
  .replace("/*COOP*/", () => coop.replaceAll("</script", "<\\/script"));
const out = Bun.argv[2] ?? "dist/snowfear.html";
const standalone = html
  .replace("/*GAME*/", () => Buffer.from(game).toString("base64"))
  .replace("/*TAILCAT*/", () => Buffer.from(network).toString("base64"));
await Bun.write(out, standalone);
console.log(`${out} ${(standalone.length / 1e6).toFixed(1)} MB`);

// Cache each compressed binary independently on a plain static host.
// The .bin suffix keeps servers from decompressing it a second time.
if (!Bun.argv[2]) {
  const publish = async (name: string, bytes: Uint8Array) => {
    const file = `${name}-${Bun.SHA256.hash(bytes, "hex").slice(0, 16)}.bin`;
    await Bun.write(`dist/site/${file}`, bytes);
    console.log(`${file} ${(bytes.length / 1e6).toFixed(1)} MB`);
    return file;
  };
  const site = html
    .replace("/*GAME*/", await publish("game", game))
    .replace("/*TAILCAT*/", await publish("tailcat", network));
  await Bun.write("dist/site/index.html", site);
}
