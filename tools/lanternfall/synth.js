// Lanternfall SPU: the Web Audio synth behind every chime and menu sound in this fork.
// Lifted unchanged from the Lanternfall Pause Menu page. All sounds are synthesised; no samples.
const NOTE = {C6:1046.5,E6:1318.5,G6:1568,B6:1975.5,C7:2093,E7:2637,G7:3136,C8:4186};
const MISHEBERAKH = [0,2,3,6,7,9,10,12,14,15,18];   // klezmer misheberakh on D: minor third, then the raised fourth
const cfg = {vol:8, echo:5, rev:5, shrill:true, monitor:true};

function makeNoise(c){
  const b = c.createBuffer(1, c.sampleRate, c.sampleRate), d = b.getChannelData(0);
  for (let i=0;i<d.length;i++) d[i] = Math.random()*2-1;
  return b;
}
function makeIR(c, dur){
  const n = Math.floor(c.sampleRate*dur), b = c.createBuffer(2, n, c.sampleRate);
  for (let ch=0; ch<2; ch++){
    const d = b.getChannelData(ch); let lp = 0;
    for (let i=0;i<n;i++){
      const t = i/c.sampleRate; lp += ((Math.random()*2-1) - lp)*0.35;
      d[i] = t < 0.008 ? 0 : lp*Math.exp(-t/0.17);
    }
  }
  return b;
}
function makeSPU(c, live){
  const s = {ctx:c, opts:cfg};
  s.master = c.createGain(); s.dry = c.createGain(); s.send = c.createGain();
  s.dry.connect(s.master);
  // the ~100 ms echo heard on the original cursor tail
  const d = c.createDelay(1); d.delayTime.value = 0.102;
  const fb = c.createGain(); fb.gain.value = 0.12;
  const lp = c.createBiquadFilter(); lp.type = 'lowpass'; lp.frequency.value = 5200;
  s.echoOut = c.createGain();
  s.send.connect(d); d.connect(lp); lp.connect(fb); fb.connect(d); lp.connect(s.echoOut); s.echoOut.connect(s.master);
  const conv = c.createConvolver(); conv.buffer = makeIR(c, 0.9);
  s.revOut = c.createGain();
  s.send.connect(conv); conv.connect(s.revOut); s.revOut.connect(s.master);
  if (live){
    s.analyser = c.createAnalyser(); s.analyser.fftSize = 2048; s.analyser.smoothingTimeConstant = 0;
    s.master.connect(s.analyser); s.analyser.connect(c.destination);
  } else s.master.connect(c.destination);
  s.noise = makeNoise(c);
  const pw = imag => c.createPeriodicWave(new Float32Array(imag.length), new Float32Array(imag));
  s.waves = {
    odd:    pw([0,1,0,.15,0,.03,0,.015]),           // cursor: square-ish, odd partials falling away fast
    sine3:  pw([0,1,0,.05]),                          // confirm body
    cancel: pw([0,1,1,.25,.18,.08,.07,.12,.05]),
    chirp:  pw([0,1,.35,.08])
  };
  applyCfg(s);
  return s;
}
function applyCfg(s){
  s.master.gain.value = cfg.vol/10*0.9;
  s.echoOut.gain.value = cfg.echo/10*0.24;
  s.revOut.gain.value = cfg.rev/10*0.26;
}
function route(s, send, pan){
  const g = s.ctx.createGain();
  if (pan && s.ctx.createStereoPanner){ const p = s.ctx.createStereoPanner(); p.pan.value = pan; g.connect(p); p.connect(s.dry); }
  else g.connect(s.dry);
  if (send){ const sg = s.ctx.createGain(); sg.gain.value = send; g.connect(sg); sg.connect(s.send); }
  return g;
}
function env(param, t, pts){
  param.setValueAtTime(0, t);
  for (const [dt, v, k] of pts){
    if (k === 'e') param.exponentialRampToValueAtTime(Math.max(v, 1e-4), t+dt);
    else param.linearRampToValueAtTime(v, t+dt);
  }
}
function tone(s, o){
  const c = s.ctx, osc = c.createOscillator(), g = c.createGain();
  if (s.waves[o.wave]) osc.setPeriodicWave(s.waves[o.wave]); else osc.type = o.wave || 'sine';
  osc.frequency.setValueAtTime(o.f, o.t);
  if (o.to) osc.frequency.exponentialRampToValueAtTime(o.to, o.t+o.glide);
  if (o.vib){
    const l = c.createOscillator(), lg = c.createGain();
    l.frequency.value = o.vib[0]; lg.gain.value = o.vib[1];
    l.connect(lg); lg.connect(osc.frequency); l.start(o.t); l.stop(o.t+o.len);
  }
  if (o.env) env(g.gain, o.t, o.env);
  else {
    const a = o.a ?? 0.0015;
    g.gain.setValueAtTime(0, o.t); g.gain.linearRampToValueAtTime(o.peak, o.t+a); g.gain.setTargetAtTime(0, o.t+a, o.tau);
  }
  let node = osc;
  if (o.lp){ const f = c.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = o.lp; osc.connect(f); node = f; }
  node.connect(g); g.connect(route(s, o.send ?? 0.5, o.pan));
  osc.start(o.t); osc.stop(o.t+o.len);
}
function noise(s, o){
  const c = s.ctx, src = c.createBufferSource(); src.buffer = s.noise;
  let node = src;
  for (const [type, f, q, to, gl] of (o.filt || [])){
    const b = c.createBiquadFilter(); b.type = type; b.Q.value = q ?? 0.7;
    b.frequency.setValueAtTime(f, o.t);
    if (to) b.frequency.exponentialRampToValueAtTime(to, o.t+gl);
    node.connect(b); node = b;
  }
  const g = c.createGain();
  if (o.env) env(g.gain, o.t, o.env);
  else {
    const a = o.a ?? 0.0008;
    g.gain.setValueAtTime(0, o.t); g.gain.linearRampToValueAtTime(o.peak, o.t+a); g.gain.setTargetAtTime(0, o.t+a, o.tau);
  }
  node.connect(g); g.connect(route(s, o.send ?? 0.3, o.pan));
  src.start(o.t, Math.random()*0.4); src.stop(o.t+o.len);
}

const SFX = {
  cursor(s, t){
    noise(s, {t, len:.014, peak:.32, tau:.0018, filt:[['highpass',2500]], send:.2});
    tone(s, {t, f:1061, peak:.11, tau:.004, len:.03, send:0});
    tone(s, {t, f:1576, wave:'odd', peak:.3, tau:.026, len:.26, send:.45});
  },
  confirm(s, t){
    for (const [d, p] of [[0,.34],[.036,.24],[.056,.28],[.085,.12]]){   // flam: a cluster of clicks
      noise(s, {t:t+d, len:.035, peak:p, tau:.006, filt:[['bandpass',2750,1.6]], send:.2});
      noise(s, {t:t+d, len:.035, peak:p*.6, tau:.005, filt:[['bandpass',9000,1.1]], send:.2});
    }
    const body = [[.002,.2],[.13,.1,'e'],[.19,.012,'e'],[.23,.0001,'e']];
    tone(s, {t, f:NOTE.C7, wave:'sine3', env:body, len:.24, send:.5});
    tone(s, {t, f:NOTE.C8, peak:.03, tau:.025, len:.15, send:.2});
    if (s.opts.shrill) tone(s, {t, f:11520, env:body.map(([d,v,k]) => [d, v*.42, k]), vib:[23,45], len:.24, send:.35});
  },
  cancel(s, t){
    tone(s, {t, f:1210, to:697, glide:.095, wave:'cancel',
      env:[[.003,.06],[.045,.19],[.095,.16],[.11,.022,'e'],[.32,.0005,'e']], len:.33, send:.45, lp:4200});
    noise(s, {t, len:.11, env:[[.01,.12],[.06,.08],[.1,.0005,'e']], filt:[['bandpass',8600,3,6500,.06]], send:.3});
    noise(s, {t, len:.11, env:[[.01,.09],[.06,.05],[.1,.0005,'e']], filt:[['bandpass',13000,3,10500,.06]], send:.3});
    noise(s, {t, len:.03, peak:.12, tau:.006, filt:[['highpass',3500]], send:.2});
  },
  decide(s, t){
    tone(s, {t, f:1170, to:3900, glide:.08, wave:'chirp',
      env:[[.012,.24],[.045,.09,'e'],[.085,.03,'e'],[.105,.0005,'e']], len:.11, send:.3});
    noise(s, {t, len:.05, peak:.07, tau:.012, filt:[['highpass',6000]], send:.3});
    tone(s, {t:t+.07, f:2390, env:[[.004,.035],[.2,.0005,'e']], len:.21, send:.5});
  },
  open(s, t){
    noise(s, {t, len:.24, env:[[.06,.11],[.2,.0005,'e']], filt:[['bandpass',700,1.3,5200,.16]], send:.6});
    [NOTE.C6, NOTE.G6, NOTE.C7].forEach((f, i) => tone(s, {t:t+i*.042, f, wave:'odd', peak:.15, tau:.03, len:.22, send:.6}));
    if (s.opts.shrill) tone(s, {t:t+.084, f:11520, peak:.03, tau:.05, len:.25, send:.4});
  },
  close(s, t){
    noise(s, {t, len:.22, env:[[.03,.1],[.18,.0005,'e']], filt:[['bandpass',5200,1.3,600,.16]], send:.6});
    [NOTE.G6, NOTE.C6].forEach((f, i) => tone(s, {t:t+.02+i*.045, f, wave:'odd', peak:.14, tau:.03, len:.2, send:.6}));
  },
  tab(s, t){
    noise(s, {t, len:.01, peak:.22, tau:.0015, filt:[['highpass',3000]], send:.2});
    tone(s, {t, f:NOTE.B6, wave:'odd', peak:.15, tau:.014, len:.08, send:.5});
    tone(s, {t:t+.03, f:NOTE.E7, wave:'odd', peak:.15, tau:.02, len:.12, send:.5});
  },
  tick(s, t, v=5){
    noise(s, {t, len:.008, peak:.18, tau:.0012, filt:[['highpass',3500]], send:.1});
    const f = 1174.7*Math.pow(2, MISHEBERAKH[v]/12);   // D6 root
    tone(s, {t, f:f*Math.pow(2, 1/12), to:f, glide:.018, wave:'odd', peak:.2, tau:.014, len:.1, send:.45});   // drops in from a half step above, a tiny krekhts
  },
  error(s, t){
    [[0,220],[.085,196]].forEach(([d, f]) => {
      for (const ff of [f, f*1.06])
        tone(s, {t:t+d, f:ff, wave:'square', env:[[.002,.07],[.055,.065],[.068,0]], len:.075, send:.25, lp:2400});
      noise(s, {t:t+d, len:.01, peak:.12, tau:.002, filt:[['highpass',2000]], send:.1});
    });
  },
  equip(s, t){
    noise(s, {t, len:.03, peak:.18, tau:.003, filt:[['bandpass',2750,2.2]], send:.25});
    tone(s, {t, f:NOTE.C7, wave:'sine3', peak:.16, tau:.05, len:.3, send:.6});
    tone(s, {t:t+.05, f:NOTE.G7, wave:'sine3', peak:.15, tau:.08, len:.45, send:.65});
    if (s.opts.shrill) tone(s, {t:t+.05, f:11520, peak:.05, tau:.07, vib:[23,45], len:.4, send:.5});
  },
  unequip(s, t){
    noise(s, {t, len:.01, peak:.16, tau:.0015, filt:[['highpass',3000]], send:.2});
    [NOTE.G6, NOTE.C6].forEach((f, i) => tone(s, {t:t+i*.05, f, wave:'odd', peak:.12, tau:.03, len:.2, send:.5}));
  },
  heal(s, t){
    const R = Math.random;
    // 1 · breath (0–0.65 s): a flurry of narrow noise swoops curving upward, like wind catching leaves
    noise(s, {t, len:.3, env:[[.03,.14],[.26,.0005,'e']], filt:[['bandpass',900,1.4,12000,.2]], send:.6, pan:-.35});
    [0,.05,.11,.18,.26,.35,.45].forEach((d, i) => {
      const f0 = 800 + R()*900, f1 = f0*(4 + R()*4), dur = .16 + R()*.12, amp = 2.4*(1 - i*.09);
      for (const [h, g] of [[1,1],[2,.5]])
        noise(s, {t:t+d, len:dur+.05, env:[[.03,amp*g],[dur*.7,amp*g*.5],[dur,.001,'e']],
          filt:[['bandpass',f0*h,12,Math.min(f1*h,17000),dur]], send:.65, pan:(i%2 ? .45 : -.45)});
    });
    for (let i=0; i<24; i++){
      const d = R()*.6, amp = .35*Math.exp(-d/.3)*(.4+R()*.6);
      noise(s, {t:t+d, len:.05, env:[[.004,amp],[.03+R()*.015,.0005,'e']], filt:[['bandpass',1800+R()*11000,3+R()*5]], send:.5, pan:R()*1.6-.8});
    }
    // 2 · bloom (0.68 s on): a bright burst, a G-major chime, then glints of pure tone scattered up high
    const t2 = t+.68;
    noise(s, {t:t2, len:.08, peak:.1, tau:.02, filt:[['highpass',2500]], send:.6});
    [[3136,.03],[3951,.024],[4699,.02]].forEach(([f, a], i) => {
      for (const c of [-5, 5])
        tone(s, {t:t2+i*.014, f:f*Math.pow(2, c/1200), env:[[.025,a],[.4,a*.2,'e'],[.85,.0005,'e']], vib:[5.5,f*.002], len:.9, send:.85, pan:c/12});
    });
    [[3520,.016],[4080,.013]].forEach(([f, a]) =>
      tone(s, {t:t2+.3, f, env:[[.12,a],[.6,a*.4,'e'],[1.05,.0005,'e']], vib:[4.5,f*.0015], len:1.07, send:.85}));
    const glint = [2349,2637,3136,3520,3951,4699,5274,6272,7040,7902,9397];
    for (let i=0; i<40; i++){
      const d = Math.pow(R(), 1.4)*.75, f = glint[Math.floor(R()*glint.length)], len = .04 + R()*.05;
      tone(s, {t:t2+d, f, env:[[.005,.018+R()*.03],[len,.0005,'e']], len:len+.01, send:.75, pan:R()*2-1});
    }
    if (s.opts.shrill) tone(s, {t:t2, f:11520, env:[[.02,.01],[.6,.0005,'e']], vib:[23,45], len:.62, send:.6});
    noise(s, {t:t2, len:.85, env:[[.16,.05],[.8,.0005,'e']], filt:[['bandpass',3000,2,9000,.6]], send:.75, pan:.35});
  },
  start(s, t){ SFX.confirm(s, t); SFX.open(s, t+.05); }
};
