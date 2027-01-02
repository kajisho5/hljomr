// hljomr.seventh-well.com に置くファイルを dist/ に作る。英語は dist/index.html、日本語は dist/ja/index.html
// パッケージは使わない。Node、git、Rust だけで動く：node build.js
const fs=require('fs'),path=require('path'),vm=require('vm'),{execFileSync}=require('child_process');
const here=__dirname,root=path.join(here,'..'),out=path.join(here,'dist'),tree=path.join(here,'build/tree'),SITE='https://hljomr.seventh-well.com';
const read=f=>fs.readFileSync(path.join(root,f),'utf8'),write=(f,s)=>{f=path.join(out,f);fs.mkdirSync(path.dirname(f),{recursive:true});fs.writeFileSync(f,s)};
const run=(cmd,args,env)=>execFileSync(cmd,args,{cwd:tree,stdio:'inherit',env:{...process.env,...env}});

// ---- 音源。ソースを写し、ブラウザ向けの差分を当てて変換する
fs.rmSync(tree,{recursive:true,force:true});fs.mkdirSync(tree,{recursive:true});
const kept=execFileSync('git',['ls-files','-z','--cached','--others','--exclude-standard','shared/keisan','shared/keisan-pluck','shared/keisan-bow','shared/keisan-strike','instruments/piano/private-core','instruments/piano/keisan-grand','instruments/*/keisan.rs','instruments/koto/keisan-koto/engine','site/engine','site/size'],{cwd:root,encoding:'utf8'}).split('\0').filter(Boolean);
for(const f of kept){const to=path.join(tree,f);fs.mkdirSync(path.dirname(to),{recursive:true});fs.copyFileSync(path.join(root,f),to)}
// site/build は .gitignore の中にあるので、git apply ではなく patch を使う
run('patch',['-p1','--forward','--fuzz=0','-i','site/engine/browser.patch']);
run('rustup',['target','add','wasm32-unknown-unknown']);
const wasm=(folder,name)=>{run('cargo',['build','--release','--locked','--target','wasm32-unknown-unknown','--manifest-path',`site/${folder}/Cargo.toml`],{RUSTFLAGS:'-Ctarget-feature=+simd128 --cfg volund_windowless',CARGO_TARGET_DIR:path.join(here,'build/target')});return fs.readFileSync(path.join(here,`build/target/wasm32-unknown-unknown/release/${name}.wasm`))};
const engine=wasm('engine','site_engine');
// ページに書く大きさ。画面を含まない音の計算だけを同じ設定で変換して、毎回測る
const kb=String(Math.round(wasm('size','sound_size').length/1000));
fs.rmSync(out,{recursive:true,force:true});write('engine.wasm',engine);console.log('音の計算だけの大きさ',kb,'KB');

// ---- 楽器の一覧。名前と分類は instruments/README.md、図はプラグインと同じもの、鳴り方は keisan.rs、DOI は I-073 から読む
const DOI={};for(const l of read('docs/disclosure/I-073/instruments.csv').split('\n')){const id=l.match(/\/instruments\/([\w-]+)\//)?.[1];if(id)DOI[id]=l.match(/,(10\.5281\/zenodo\.\d+),/)[1]}
const SELF={clavichord:'tangent',clavinet:'tangent','pipe-organ':'wind',piano:'piano'},all=[];let group='';
for(const l of read('instruments/README.md').split('\n')){
  if(l.startsWith('## '))group=l.slice(3);
  const m=l.match(/^\| \[([^/]+) \/ (.+?)\]\(([\w-]+)/);if(!m)continue;
  const[,en,ja,id]=m;let how=SELF[id],live=false;
  if(!how){const s=read(`instruments/${id}/keisan.rs`);how=s.match(/\.\.(pluck|strike|cycle|koto|live)\(/)?.[1];if(how=='koto')how='pluck';if(how=='live'){const[,kind]=s.match(/&(\w+)::/);how={plucks:'pluck',bows:'BOW',strikes:'strike'}[kind];live=true}if(how=='cycle')how=s.match(/\b(BOW|JET|CONE|TUBE|LIP|TONGUE)\b/)?.[1]}
  if(!how)throw Error(`${id}: 鳴り方が読み取れない`);
  if(!DOI[id])throw Error(`${id}: DOI がない`);
  all.push({id,en,ja,group,how,live,doi:DOI[id],svg:read(`shared/keisan/window/pictures/${id}.svg`)});
}
if(all.length!=100||new Set(all.map(o=>o.id)).size!=100)throw Error(`楽器が 100 種類ではない：${all.length}`);
write('instruments.json','[\n'+all.map(o=>JSON.stringify(o)).join(',\n')+'\n]\n');

// ---- ページ
const EN=vm.runInNewContext(read('site/page/words.js')+';EN'),page=read('site/page/index.html'),text=s=>s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/"/g,'&quot;');
const LANGS=[
  {lang:'en',at:'/',other:'/ja/',olang:'ja',oname:'日本語',locale:'en_US',title:'HLJOMR: 100 instruments, no recordings',description:'HLJOMR is open source in Rust that calculates how 100 instruments make sound, without recordings. Play all of them on this page.'},
  {lang:'ja',at:'/ja/',other:'/',olang:'en',oname:'English',locale:'ja_JP',title:'HLJOMR（ヒョームル）｜録音を使わない、100の楽器',description:'HLJOMR（ヒョームル）は、楽器が鳴るしくみを計算して音にする、Rustのオープンソースです。100種類の楽器を、このページで弾けます。'}];
for(const l of LANGS){
  const used=new Set(),say=k=>{used.add(k);if(!(k in EN))throw Error(`英語の文がない：${k}`);return EN[k]};let s=page;
  s=s.replace(/(<(\w+)\b[^>]*?) data-t="(\w+)"([^>]*>)([\s\S]*?)(<\/\2>)/g,(_,a,tag,k,b,words,shut)=>{const en=say(k);return a+b+(l.lang=='en'?en:words)+shut});
  s=s.replace(/aria-label="([^"]+)"/g,(_,k)=>{const en=say(k);return`aria-label="${l.lang=='en'?en:k}"`});
  const spare=Object.keys(EN).filter(k=>!used.has(k));if(spare.length)throw Error('使われていない英語の文：'+spare);
  const head=`<link rel="canonical" href="${SITE}${l.at}">
${LANGS.map(o=>`<link rel="alternate" hreflang="${o.lang}" href="${SITE}${o.at}">`).join('\n')}
<link rel="alternate" hreflang="x-default" href="${SITE}/">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon.png">
<meta name="theme-color" content="#ffffff">
<meta property="og:type" content="website">
<meta property="og:site_name" content="HLJOMR">
<meta property="og:title" content="${text(l.title)}">
<meta property="og:description" content="${text(l.description)}">
<meta property="og:url" content="${SITE}${l.at}">
<meta property="og:locale" content="${l.locale}">
<meta property="og:image" content="${SITE}/card-${l.lang}.png">
<meta property="og:image:width" content="1280">
<meta property="og:image:height" content="640">
<meta property="og:image:alt" content="${text(l.title)}">
<meta name="twitter:card" content="summary_large_image">`;
  s=s.replace(/\{(\w+)\}/g,(all,k)=>k=='head'?head:k=='kb'?kb:k in l?text(l[k]):all);
  if(l.lang=='en'){const left=s.replace(/<a class="tongue".*?<\/a>/,'').match(/[ぁ-んァ-ヶ一-龠]+/);if(left)throw Error('英語のページに日本語が残っている：'+left[0])}
  write(l.at+'index.html',s);
}
const voice=read('site/page/voice.js');
for(const f of['style.css','page.js','tunes.js','voice.js','geist-license.txt'])write(f,read('site/page/'+f));
{const s=read('site/page/sand.js'),n=s.split('{kb}').length-1;if(n!=1)throw Error('sand.js の {kb} が 1 か所ではない');write('sand.js',s.replace('{kb}',kb))}
write('geist.woff2',fs.readFileSync(path.join(here,'page/geist.woff2')));
for(const f of['worklet.js','worker.js'])write(f,voice+read('site/page/'+f));
fs.cpSync(path.join(here,'files'),out,{recursive:true});
write('sitemap.xml',`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${LANGS.map(l=>`<url><loc>${SITE}${l.at}</loc>${LANGS.map(o=>`<xhtml:link rel="alternate" hreflang="${o.lang}" href="${SITE}${o.at}"/>`).join('')}</url>`).join('\n')}
</urlset>
`);
write('robots.txt',`User-agent: *\nAllow: /\nSitemap: ${SITE}/sitemap.xml\n`);
// AI 向けの案内は、リポジトリの llms.txt をそのまま置く
write('llms.txt',read('llms.txt'));
for(const f of fs.readdirSync(out))if(fs.statSync(path.join(out,f)).isFile())console.log(f,fs.statSync(path.join(out,f)).size);
