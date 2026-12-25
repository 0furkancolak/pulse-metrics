// Draws the PNG files and packaging/macos/icon.icns from assets/logo/logo.svg.
// Only needed after the logo changed: node packaging/make-icon.js, with Playwright installed.
const fs = require("fs");
const path = require("path");
const { chromium } = require("playwright");

const root = path.join(__dirname, "..");
const logo = path.join(root, "assets/logo");

// The type of an entry stands for its size and for whether it is meant for Retina displays.
const ICNS_ENTRIES = [
  ["icp4", 16], ["icp5", 32], ["ic07", 128], ["ic08", 256], ["ic09", 512],
  ["ic11", 32], ["ic12", 64], ["ic13", 256], ["ic14", 512], ["ic10", 1024],
];

function sized(svg, size) {
  return svg.replace(
    'width="1024" height="1024"',
    `width="${size}" height="${size}" style="display:block"`,
  );
}

const socialPage = (svg) => `
  <body style="margin:0;height:640px;display:flex;align-items:center;background:#e9ece7;color:#14170f;
               font-family:Inter,'Helvetica Neue',sans-serif">
    <div style="margin-left:56px">${sized(svg, 480)}</div>
    <div style="margin-left:24px;width:640px">
      <div style="font-size:84px;font-weight:700;letter-spacing:-2px">Pulse Metrics</div>
      <div style="margin-top:20px;font-size:34px;line-height:46px;color:#3f473d">
        CPU, memory, disk and network at a glance, in a window, a terminal or Prometheus.
      </div>
    </div>`;

async function draw(page, html, width, height) {
  await page.setViewportSize({ width, height });
  await page.setContent(html);
  return page.screenshot({ omitBackground: true });
}

// A block is its type, its length with these eight bytes included, and its content.
function block(type, content) {
  const header = Buffer.alloc(8);
  header.write(type, "latin1");
  header.writeUInt32BE(content.length + header.length, 4);
  return Buffer.concat([header, content]);
}

async function main() {
  const svg = fs.readFileSync(path.join(logo, "logo.svg"), "utf8");
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const images = new Map();
  for (const size of new Set(ICNS_ENTRIES.map(([, size]) => size))) {
    images.set(size, await draw(page, `<body style="margin:0">${sized(svg, size)}`, size, size));
  }
  const social = await draw(page, socialPage(svg), 1280, 640);
  await browser.close();

  const entries = ICNS_ENTRIES.map(([type, size]) => block(type, images.get(size)));
  fs.writeFileSync(path.join(root, "packaging/macos/icon.icns"), block("icns", Buffer.concat(entries)));
  fs.writeFileSync(path.join(logo, "icon-1024.png"), images.get(1024));
  fs.writeFileSync(path.join(logo, "social.png"), social);
}

main();
