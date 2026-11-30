// 汇总各平台更新包的签名，生成 Tauri 自动更新清单 latest.json，并删掉已用过的 .sig。
// 应用启动时读 releases/latest/download/latest.json 判断有没有新版本。
// 用法：node latest-json.mjs <产物目录> <标签>；缺任何一个平台的签名都直接报错，不发残缺的清单
import { readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';

const [dir, tag] = process.argv.slice(2);
const version = tag.replace(/^v/, '');
const base = `https://github.com/MoYiC6/fanqie-desktop/releases/download/${tag}`;

// 平台键是 Tauri 约定的 <系统>-<架构>，值是 release.yml 整理产物时起的文件名后缀
const PLATFORMS = {
  'darwin-aarch64': 'mac-arm64.app.tar.gz',
  'darwin-x86_64': 'mac-x64.app.tar.gz',
  'windows-x86_64': 'win-x64.exe',
  'linux-x86_64': 'linux-x86_64.AppImage',
};

const platforms = {};
for (const [key, suffix] of Object.entries(PLATFORMS)) {
  const file = `fanqie-desktop-${version}-${suffix}`;
  platforms[key] = { url: `${base}/${file}`, signature: readFileSync(`${dir}/${file}.sig`, 'utf8').trim() };
}

writeFileSync(`${dir}/latest.json`, JSON.stringify({
  version,
  notes: `https://github.com/MoYiC6/fanqie-desktop/releases/tag/${tag}`,
  pub_date: new Date().toISOString(),
  platforms,
}, null, 2));

for (const f of readdirSync(dir)) {
  if (f.endsWith('.sig')) rmSync(`${dir}/${f}`);
}
