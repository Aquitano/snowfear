// Puts the WebAssembly, its loader and the page into one HTML file, so it also opens from disk.
const wasm = await Bun.file("target/web/snowfear.wasm").bytes();
const loader = await Bun.file("target/web/snowfear.js").text();
const page = await Bun.file("web/index.html").text();
const packed = Buffer.from(Bun.gzipSync(wasm, { level: 9 })).toString("base64");

const html = page
  .replace("/*LOADER*/", () => loader.replaceAll("</script", "<\\/script"))
  .replace("/*GAME*/", () => packed);
const out = Bun.argv[2] ?? "dist/snowfear.html";
await Bun.write(out, html);
console.log(`${out} ${(html.length / 1e6).toFixed(1)} MB`);
