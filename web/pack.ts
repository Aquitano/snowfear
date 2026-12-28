// Puts the WebAssembly, its loader and the page into one HTML file, so it also opens from disk.
const wasm = await Bun.file("target/web/snowfear.wasm").bytes();
const loader = await Bun.file("target/web/snowfear.js").text();
const page = await Bun.file("web/index.html").text();
const scene = await Bun.file("web/approach.svg").text();
const font = Buffer.from(await Bun.file("assets/fonts/Jersey10-Regular.ttf").bytes()).toString("base64");
const license = await Bun.file("assets/fonts/OFL.txt").text();
const icon = Buffer.from(await Bun.file("assets/icon.svg").bytes()).toString("base64");
const packed = Buffer.from(Bun.gzipSync(wasm, { level: 9 })).toString("base64");

const html = page
  .replace("/*ICON*/", () => icon)
  .replace("/*JERSEY*/", () => font)
  .replace("<!--SCENE-->", () => scene)
  .replace("/*OFL*/", () => license.replaceAll("<", "&lt;"))
  .replace("/*LOADER*/", () => loader.replaceAll("</script", "<\\/script"))
  .replace("/*GAME*/", () => packed);
const out = Bun.argv[2] ?? "dist/snowfear.html";
await Bun.write(out, html);
console.log(`${out} ${(html.length / 1e6).toFixed(1)} MB`);
