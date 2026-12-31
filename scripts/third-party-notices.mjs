import fs from 'node:fs'
import path from 'node:path'
const lock=JSON.parse(fs.readFileSync('package-lock.json','utf8'))
fs.mkdirSync('licenses',{recursive:true})
for(const f of fs.readdirSync('licenses'))if(f!=='gorilla-websocket.txt'&&f!=='golang-x-net.txt')fs.unlinkSync(path.join('licenses',f))
const rows=[]
const seen=new Set()
for(const [location,meta] of Object.entries(lock.packages)){
 if(!location.includes('node_modules/')||meta.dev||meta.link)continue
 const name=location.split('node_modules/').at(-1)
 const key=`${name}@${meta.version}`
 if(seen.has(key))continue
 seen.add(key)
 let installed=location
 if(!fs.existsSync(`${installed}/package.json`))installed=`node_modules/${name}`
 let pkg={}
 try{pkg=JSON.parse(fs.readFileSync(`${installed}/package.json`,'utf8'))}catch{}
 rows.push([name,meta.version,meta.license||pkg.license||'See package distribution'])
 if(pkg.version!==meta.version)continue
 const parts=[]
 for(const file of fs.readdirSync(installed)){
  if(/^(licen[cs]e|copying|notice)([.-]|$)/i.test(file)&&fs.statSync(path.join(installed,file)).isFile())parts.push(`${file}\n\n${fs.readFileSync(path.join(installed,file),'utf8')}`)
 }
 if(parts.length)fs.writeFileSync(`licenses/${key.replaceAll('/','__')}.txt`,parts.join('\n\n---\n\n'))
}
rows.sort((a,b)=>a[0].localeCompare(b[0]))
let rustSection = ''
if (fs.existsSync('linux/Cargo.lock')) {
  rustSection += '\n\nLinux community client Rust dependencies (full 186-crate resolved inventory in `linux/THIRD_PARTY_NOTICES.md` and upstream license/copyright texts in `linux/THIRD_PARTY_LICENSES.txt`, generated from `linux/Cargo.lock`): direct dependencies (`base64`, `clap`, `futures-util`, `gtk4`, `libc`, `reqwest`, `serde`, `serde_json`, `thiserror`, `tokio`, `tokio-tungstenite`, `url`, `zeroize`) and their Linux x86_64 transitive dependency graph use permissive licenses (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unicode-3.0`, `CDLA-Permissive-2.0`, `MPL-2.0`, `Zlib`, `CC0-1.0`, and `Apache-2.0 AND ISC` for `ring`). The optional `r-efi` crate present in `Cargo.lock` is multi-licensed `MIT OR Apache-2.0 OR LGPL-2.1-or-later` and is not linked into the Linux x86_64 build. On Linux desktops, `luna-community-linux` dynamically links system `libgtk-4-1` (`LGPL-2.1+`), and `luna-audio-helper` / `luna-community-linux` optionally load `libpulse-simple.so.0` (`LGPL-2.1+`), `libgtk4-layer-shell.so.0` (`MIT`), and `libX11.so.6` (`MIT/X11`) at runtime via `dlopen`.'
}
if (fs.existsSync('windows/Cargo.lock')) {
  rustSection += '\n\nWindows community client Rust dependencies (full 156-crate resolved inventory in `windows/THIRD_PARTY_NOTICES.md` and upstream license/copyright texts in `windows/THIRD_PARTY_LICENSES.txt`, generated from `windows/Cargo.lock` for `x86_64-pc-windows-msvc`): direct dependencies (`base64`, `clap`, `futures-util`, `reqwest`, `serde`, `serde_json`, `thiserror`, `tokio`, `tokio-tungstenite`, `url`, `windows`, `windows-core`, `zeroize`) and their entire Windows x86_64 transitive dependency graph use permissive licenses (`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `BSL-1.0`, `ISC`, `Unicode-3.0`, `CDLA-Permissive-2.0`, `Zlib`, `Unlicense`, and `Apache-2.0 AND ISC` for `ring`). No GPL, AGPL, or LGPL crates are linked; desktop rendering uses built-in Windows Direct2D/DirectWrite/Win32 system APIs.'
}
fs.writeFileSync('THIRD_PARTY_NOTICES.md',`# Third-party notices\n\nLuna Translator application code is Apache-2.0. Dependencies and fonts retain their own licenses. This inventory comes from non-development entries in package-lock.json, including optional platform packages; available LICENSE/NOTICE texts from the generation host are copied to licenses/. Platform binaries are installed from npm for the destination platform and carry their upstream license. Fontsource Noto Sans SC, Noto Serif SC and Poppins, including the Welcome Noto Serif subset, use SIL OFL-1.1.\n\n| Package | Version | License |\n|---|---|---|\n${rows.map(r=>`| ${r.join(' | ')} |`).join('\n')}\n\nGo dependencies:\n\n- github.com/gorilla/websocket v1.5.4-0.20240701034025-d67f41855da4, BSD-2-Clause (licenses/gorilla-websocket.txt).\n- golang.org/x/net v0.63.0, BSD-3-Clause (licenses/golang-x-net.txt).${rustSection}\n\nLuna product images and application assets were supplied with the application source. This license grants no endorsement or trademark rights; deployments should identify themselves as independently operated.\n`)
console.log(`Recorded ${rows.length} dependency entries`)
