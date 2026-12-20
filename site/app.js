'use strict';
const copy={en:{language:'Language',theme:'Theme',open:'Open Studio →',intro:'Schematics, components, reports and 3D panel layout. One electrical engineering workspace.',schematics:'Schematics',parts:'Parts database',panel:'3D panels',start:'Start designing →',local:'Open the native editor. Start a new project or choose its built-in examples. Save your project to your device.',symbolic:'Electrical workspace illustration',native:'The Studio contains the actual native editor, component library, project examples and 3D layout tools.',back:'← Product home',loading:'Loading native editor…',ready:'Native editor loaded',contact:'Contact & links',engine:'OpenECraft engine · licences retained'},de:{language:'Sprache',theme:'Design',open:'Studio öffnen →',intro:'Schaltpläne, Bauteile, Berichte und 3D-Schaltschrankplanung. Ein Arbeitsplatz für Elektrotechnik.',schematics:'Schaltpläne',parts:'Bauteildatenbank',panel:'3D-Schaltschränke',start:'Planung beginnen →',local:'Öffnen Sie den nativen Editor. Starten Sie ein neues Projekt oder wählen Sie ein integriertes Beispiel. Speichern Sie Ihr Projekt auf Ihrem Gerät.',symbolic:'Illustration eines elektrischen Arbeitsplatzes',native:'Das Studio enthält den echten Editor, die Bauteilbibliothek, Projektbeispiele und 3D-Planungswerkzeuge.',back:'← Produktstartseite',loading:'Nativer Editor wird geladen…',ready:'Nativer Editor geladen',contact:'Kontakt & Links',engine:'OpenECraft-Engine · Lizenzen erhalten'},yo:{language:'Èdè',theme:'Àwọ̀',open:'Ṣí Studio →',intro:'Àwòrán iná, àwọn ẹ̀yà, ìròyìn àti ètò pánẹ́ẹ̀lì 3D. Ààyè iṣẹ́ ẹ̀rọ iná kan.',schematics:'Àwòrán iná',parts:'Àkójọ àwọn ẹ̀yà',panel:'Pánẹ́ẹ̀lì 3D',start:'Bẹ̀rẹ̀ iṣẹ́ →',local:'Ṣí olùṣàtúnṣe gidi. Bẹ̀rẹ̀ iṣẹ́ tuntun tàbí yan àpẹẹrẹ tó wà nínú rẹ̀. Fi iṣẹ́ rẹ pamọ́ sí ẹ̀rọ rẹ.',symbolic:'Àpèjúwe ààyè iṣẹ́ iná',native:'Studio ní olùṣàtúnṣe gidi, àkójọ ẹ̀yà, àpẹẹrẹ iṣẹ́ àti irinṣẹ́ ètò 3D.',back:'← Ojú ìbẹ̀rẹ̀',loading:'Olùṣàtúnṣe ń wọlé…',ready:'Olùṣàtúnṣe ti ṣí',contact:'Ìbánisọ̀rọ̀ àti ìjápọ̀',engine:'Ẹ́ńjìnnì OpenECraft · a pa àṣẹ ìlò mọ́'},pcm:{language:'Language',theme:'Look',open:'Open Studio →',intro:'Circuit drawings, parts, reports and 3D panel design. One place for electrical engineering work.',schematics:'Circuit drawings',parts:'Parts database',panel:'3D panels',start:'Start your design →',local:'Open di real editor. Start new project or choose di examples inside. Save your project for your device.',symbolic:'Electrical workspace illustration',native:'Studio get di real editor, component library, project examples and 3D design tools.',back:'← Product home',loading:'Di real editor dey load…',ready:'Di real editor don load',contact:'Contact & links',engine:'OpenECraft engine · licences still dey'}};
Object.assign(copy["en"],{"workspace": "SCHEMATICS / PANEL ENGINEERING", "eyebrow": "ONE PROJECT. EVERY CONNECTION.", "headline": "From circuit\nto cabinet.", "intro": "Draw the circuit. Place the hardware. Take the design into 3D.", "catalogue": "Explore the parts ↗", "outputs": "Drawings & BOM", "capture": "EDITOR CAPTURE", "wiring": "Wiring", "thermal": "Thermal view", "captureNote": "Actual editor capture. Open Studio to edit.", "included": "BUNDLED CATALOGUES", "catalogueAll": "View all ↗", "catalogueTitle": "The component catalogue", "catalogueNote": "Bundled manufacturer data: dimensions, electrical ratings and part numbers. Check current manufacturer data before manufacture.", "toggleTheme": "Switch light / dark", "local": "Start fresh or choose a built-in example. Save the project to your device."});
Object.assign(copy["de"],{"workspace": "SCHALTPLÄNE / SCHALTSCHRANKPLANUNG", "eyebrow": "EIN PROJEKT. JEDE VERBINDUNG.", "headline": "Vom Schaltplan\nzum Schaltschrank.", "intro": "Schaltplan zeichnen. Geräte platzieren. Die Planung in 3D prüfen.", "catalogue": "Bauteile entdecken ↗", "outputs": "Zeichnungen & Stückliste", "capture": "EDITOR-AUFNAHME", "wiring": "Verdrahtung", "thermal": "Wärmeansicht", "captureNote": "Echte Editor-Aufnahme. Im Studio bearbeiten.", "included": "ENTHALTENE KATALOGE", "catalogueAll": "Alle ansehen ↗", "catalogueTitle": "Der Bauteilkatalog", "catalogueNote": "Mitgelieferte Herstellerdaten: Abmessungen, elektrische Werte und Artikelnummern. Vor der Fertigung aktuelle Herstellerdaten prüfen.", "toggleTheme": "Hell / Dunkel wechseln", "local": "Neu beginnen oder ein integriertes Beispiel wählen. Projekt auf Ihrem Gerät speichern."});
Object.assign(copy["yo"],{"workspace": "ÀWÒRÁN INÁ / ÈTÒ PÁNẸ́Ẹ̀LÌ", "eyebrow": "IṢẸ́ KAN. GBOGBO ÌSOPỌ̀.", "headline": "Láti àwòrán iná\nsí pánẹ́ẹ̀lì.", "intro": "Ya àwòrán iná. Gbé àwọn ohun èlò sí ipò. Ṣàyẹ̀wò ètò náà ní 3D.", "catalogue": "Ṣàyẹ̀wò àwọn ẹ̀yà ↗", "outputs": "Àwòrán àti àkójọ ẹ̀yà", "capture": "ÀWÒRÁN OLÙṢÀTÚNṢE", "wiring": "Ìsopọ̀ okùn", "thermal": "Ìwòran ooru", "captureNote": "Àwòrán olùṣàtúnṣe gidi. Ṣí Studio láti ṣàtúnṣe.", "included": "ÀWỌN ÀKÓJỌ TÓ WÀ", "catalogueAll": "Wo gbogbo rẹ̀ ↗", "catalogueTitle": "Àkójọ àwọn ẹ̀yà", "catalogueNote": "Àlàyé olùpèsè tó wà nínú: ìwọ̀n, iye iná àti nọ́ńbà ẹ̀yà. Ṣàyẹ̀wò àlàyé olùpèsè tuntun kí o tó ṣe é.", "toggleTheme": "Yí ìmọ́lẹ̀ / dúdú padà", "local": "Bẹ̀rẹ̀ iṣẹ́ tuntun tàbí yan àpẹẹrẹ. Fi iṣẹ́ rẹ pamọ́ sí ẹ̀rọ rẹ."});
Object.assign(copy["pcm"],{"workspace": "CIRCUIT DRAWINGS / PANEL DESIGN", "eyebrow": "ONE PROJECT. EVERY CONNECTION.", "headline": "From circuit\nto cabinet.", "intro": "Draw di circuit. Place di hardware. Check your design for 3D.", "catalogue": "Check di parts ↗", "outputs": "Drawings & parts list", "capture": "REAL EDITOR CAPTURE", "wiring": "Wiring", "thermal": "Heat view", "captureNote": "Na real editor capture. Open Studio to edit am.", "included": "CATALOGUES WEY DEY INSIDE", "catalogueAll": "See all ↗", "catalogueTitle": "Di component catalogue", "catalogueNote": "Manufacturer data wey dey inside: sizes, electrical ratings and part numbers. Check current manufacturer data before you build am.", "toggleTheme": "Change light / dark", "local": "Start fresh or choose example wey dey inside. Save di project for your device."});
let language='en',theme='dark',mounted=false;try{language=localStorage.getItem('AdigunElectPlan.language')||'en';theme=localStorage.getItem('AdigunElectPlan.theme')||'dark'}catch{}if(!copy[language])language='en';if(!['dark','light'].includes(theme))theme='dark';
function render(){retry.textContent=retryLabels[language];document.documentElement.lang=language;document.documentElement.dataset.theme=theme;document.getElementById('language').value=language;for(const e of document.querySelectorAll('[data-copy]'))e.textContent=copy[language][e.dataset.copy];}
document.getElementById('language').addEventListener('change',e=>{language=e.target.value;try{localStorage.setItem('AdigunElectPlan.language',language)}catch{}render()});document.getElementById('theme').addEventListener('click',()=>{theme=theme==='dark'?'light':'dark';try{localStorage.setItem('AdigunElectPlan.theme',theme)}catch{}render()});
// Some Chrome shortcuts launch the bare origin instead of the manifest URL.
if (!location.hash && matchMedia('(display-mode: standalone)').matches) {
  history.replaceState(null, '', '#studio');
}
const startup = document.getElementById('startup');
const statusLabel = document.getElementById('status');
const frame = document.getElementById('editor');
const retry = document.createElement('button');
const retryLabels = {
  en: 'Studio unavailable. Retry loading',
  de: 'Studio nicht verfügbar. Erneut laden',
  yo: 'Studio kò sí. Gbìyànjú lẹ́ẹ̀kan sí i',
  pcm: 'Studio no load. Try again'
};
function setStatus(key) {
  statusLabel.dataset.copy = key;
  statusLabel.textContent = copy[language][key];
}
const guestLabels = {
  en: ['Shared browser?', 'Anyone using this browser profile can reopen its local work. For a temporary session, download your project before closing.', 'Start temporary session', 'Resume browser workspace', 'Temporary · Save a file before closing'],
  de: ['Gemeinsamer Browser?', 'Jeder in diesem Browserprofil kann lokale Projekte öffnen. Speichern Sie temporäre Arbeiten vor dem Schließen als Datei.', 'Temporär starten', 'Lokale Arbeit fortsetzen', 'Temporär · Vor dem Schließen speichern'],
  yo: ['Ẹ ń lo ẹ̀rọ pọ̀?', 'Ẹnikẹ́ni tó ń lo prófáìlì yìí lè ṣí iṣẹ́ tó wà níbí. Fún iṣẹ́ ìgbà díẹ̀, gba fáìlì rẹ sílẹ̀ kí o tó pa á.', 'Bẹ̀rẹ̀ iṣẹ́ ìgbà díẹ̀', 'Tẹ̀ síwájú pẹ̀lú iṣẹ́ àtijọ́', 'Ìgbà díẹ̀ · Fi fáìlì pamọ́ kí o tó pa á'],
  pcm: ['Una dey share browser?', 'Anybody wey use dis browser profile fit open work wey dey here. If na temporary work, download am before you close.', 'Start temporary work', 'Continue work for browser', 'Temporary · Save file before you close']
};
const workspaceKey = 'AdigunElectPlan.browserWorkspace';
const accountWorkspace = location.search === '?account';
let temporary = false;
async function chooseWorkspace() {
  if (accountWorkspace) { launch(); return; }
  let existing = true;
  try {
    existing = [workspaceKey, 'file_name', 'project_packed', 'project'].some(key => localStorage.getItem(key) !== null);
    if (!existing && typeof indexedDB.databases === 'function') {
      existing = (await indexedDB.databases()).some(db => db.name === 'OpenECraft-store');
    }
  } catch { existing = true; }
  if (!existing) { launch(); return; }
  const box = document.createElement('section');
  box.id = 'workspace-choice';
  const [title, note, fresh, resume] = guestLabels[language];
  for (const [tag, text] of [['h2', title], ['p', note]]) {
    const child = document.createElement(tag);
    child.textContent = text;
    box.append(child);
  }
  for (const [mode, label] of [['temporary', fresh], ['resume', resume]]) {
    const button = document.createElement('button');
    button.id = mode + '-workspace';
    button.textContent = label;
    button.addEventListener('click', () => {
      temporary = mode === 'temporary';
      launch();
    });
    box.append(button);
  }
  startup.removeAttribute('data-copy');
  statusLabel.textContent = '';
  startup.replaceChildren(box);
  box.querySelector('button').focus();
}
function launch() {
  startup.removeAttribute('data-copy');
  setStatus('loading');
  startup.hidden = false;
  startup.textContent = copy[language].loading;
  const started = Date.now();
  function failed() {
    clearInterval(timer);
    retry.textContent = retryLabels[language];
    startup.replaceChildren(retry);
    startup.hidden = false;
    frame.hidden = true;
    frame.removeAttribute('src');
    statusLabel.textContent = '';
  }
  const timer = setInterval(() => {
    try {
      const doc = frame.contentDocument;
      if (doc?.URL !== 'about:blank' && doc?.readyState === 'complete') {
        const canvas = doc.querySelector('#openecraft_canvas');
        if (!canvas || (doc.querySelector('#loading') && !doc.querySelector('#loading-track'))) {
          failed();
          return;
        }
        startup.hidden = true;
        if (canvas.width && !doc.querySelector('#loading')) {
          clearInterval(timer);
          setStatus('ready');
          if (temporary) {
            statusLabel.textContent = guestLabels[language][4];
          } else if (!accountWorkspace) {
            try { localStorage.setItem(workspaceKey, '1'); } catch {}
          }
          return;
        }
      }
      if (!doc || Date.now() - started > 180000) failed();
    } catch { failed(); }
  }, 250);
  frame.hidden = false;
  frame.src = accountWorkspace ? 'studio/?account' : temporary ? 'studio/#temporary' : 'studio/';
}
retry.addEventListener('click', launch);
function prepareOffline() {
  if ('serviceWorker' in navigator) {
    navigator.serviceWorker.register('./studio-worker.js').catch(() => {
      console.warn('ElectPlan offline setup unavailable');
    });
  }
}
function route() {
  const studio = location.hash === '#studio';
  document.body.classList.toggle('in-studio', studio);
  document.getElementById('landing').hidden = studio;
  document.getElementById('workspace').hidden = !studio;
  if (studio && !mounted) {
    mounted = true;
    chooseWorkspace();
    prepareOffline();
  }
}
window.addEventListener('appinstalled', prepareOffline);
window.addEventListener('hashchange', route);
window.addEventListener('message', event => {
  if (event.origin === location.origin && event.source === frame.contentWindow &&
      event.data === 'electplan-product-home') location.hash = '';
});
fetch('assets/navigation.json').then(r=>{if(!r.ok)throw Error('Navigation unavailable');return r.json()}).then(n=>{for(const b of n.brands){const a=document.createElement('a');a.href=b.url;a.title=b.name;a.setAttribute('aria-label',b.name);const icon=document.createElement('span');icon.textContent=b.icon;const name=document.createElement('span');name.className='brand-name';name.textContent=' '+b.name;a.append(icon,name);document.getElementById('brands').append(a)}for(const b of n.footer){const a=document.createElement('a');a.href=b.url;a.textContent=b.name;document.getElementById('footer-links').append(a)}}).catch(e=>console.error(e));document.addEventListener('keydown',e=>{if(e.key==='Escape'){const menu=document.getElementById('contacts');if(menu.open){menu.open=false;menu.querySelector('summary').focus()}}});render();route();

// Floating preference shells: hover on a mouse, click on touch, keyboard-native details.
for(const menu of document.querySelectorAll('.drop')){
 const summary=menu.querySelector('summary');const place=()=>{const panel=menu.querySelector('.drop-panel');panel.style.top=matchMedia('(max-width:680px)').matches?summary.getBoundingClientRect().bottom+'px':''};
 menu.addEventListener('pointerenter',e=>{if(e.pointerType==='mouse'){place();for(const other of document.querySelectorAll('.drop'))if(other!==menu)other.open=false;menu.open=true}});
 menu.addEventListener('pointerleave',e=>{if(e.pointerType==='mouse')menu.open=false});
 summary.addEventListener('click',e=>{place();if(e.detail>0&&matchMedia('(hover:hover)').matches){e.preventDefault();menu.open=true}});
}
document.addEventListener('click',e=>{for(const menu of document.querySelectorAll('.drop'))if(!menu.contains(e.target))menu.open=false});
document.addEventListener('keydown',e=>{if(e.key==='Escape')for(const menu of document.querySelectorAll('.drop'))if(menu.open){const focused=menu.contains(document.activeElement);menu.open=false;if(focused)menu.querySelector('summary').focus()}});
for(const button of document.querySelectorAll('[data-capture]'))button.addEventListener('click',()=>{document.getElementById('product-capture').src='assets/product/'+button.dataset.capture+'.webp';for(const other of document.querySelectorAll('[data-capture]'))other.setAttribute('aria-pressed',String(other===button))});
let catalogue=[],catalogueOpener=null;
const dialog=document.getElementById('catalogue-dialog'),search=document.getElementById('catalogue-search');
function showParts(){
 const query=search.value.toLowerCase().trim();const found=catalogue.filter(p=>(p.number+' '+p.manufacturer+' '+p.description+' '+p.group).toLowerCase().includes(query));const host=document.getElementById('catalogue-results');host.replaceChildren();
 for(const part of found.slice(0,30)){
  const row=document.createElement('article');row.className='part-row';row.setAttribute('role','listitem');const title=document.createElement('strong');title.textContent=part.number;const dims=document.createElement('span');dims.className='part-dims';dims.textContent=[part.width,part.height,part.depth].map(v=>v??'—').join(' × ')+' mm';const text=document.createElement('small');text.textContent=part.manufacturer+' · '+part.description;const rating=document.createElement('small');rating.textContent=[part.voltage,part.current].filter(Boolean).join(' / ');row.append(title,dims,text,rating);host.append(row);
 }
 document.getElementById('catalogue-count').textContent=found.length+' / '+catalogue.length+' · '+Math.min(found.length,30)+' '+({en:'shown — refine your search',de:'angezeigt — Suche verfeinern',yo:'tí a fi hàn — tún wá',pcm:'dey show — narrow your search'})[language];
}
for(const id of ['catalogue-open','catalogue-more'])document.getElementById(id).addEventListener('click',e=>{catalogueOpener=e.currentTarget;dialog.showModal();showParts();search.focus()});
document.getElementById('catalogue-close').addEventListener('click',()=>dialog.close());dialog.addEventListener('close',()=>catalogueOpener?.focus());search.addEventListener('input',showParts);
fetch('assets/catalogue.json').then(r=>{if(!r.ok)throw Error('Catalogue unavailable');return r.json()}).then(data=>{catalogue=data.parts;if(dialog.open)showParts()}).catch(()=>{document.getElementById('catalogue-count').textContent='Catalogue unavailable';});
