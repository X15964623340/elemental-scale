(function(){
  if (window.__bnReady) { if (window.__bnResume) window.__bnResume(); return; }
  window.__bnReady = 1;
  let ctx = null, master = null;
  const PITCH = [523.25, 493.88, 440.00, 392.00, 349.23, 329.63, 293.66, 261.63];
  const DRUM_PITCH = [3.0, 2.0, 1.5, 1.0];
  // kind: 0=打击 1=持续音；w=波形；noise=噪声量；lp/hp=滤波；f=基频；mult=倍频；dur；vol
  const V = [
    {k:0, noise:.9, lp:900,  hp:0,    f:70,  mult:1,   dur:.22, vol:.45},
    {k:0, noise:.8, lp:0,    hp:1500, f:120, mult:1,   dur:.13, vol:.40},
    {k:1, w:'square', noise:0, f:320, mult:1, dur:.08, vol:.38},
    {k:1, w:'sine',  noise:.7, hp:2000, f:880, mult:1, dur:.11, vol:.33},
    {k:0, noise:.6, lp:0,    hp:2500, f:0,   mult:1,   dur:.06, vol:.30},
    {k:0, noise:.9, lp:400,  hp:0,    f:55,  mult:1,   dur:.35, vol:.50},
    {k:1, w:'triangle', noise:0, f:0, mult:.25, dur:.32, vol:.55},
    {k:1, w:'sawtooth', noise:0, f:0, mult:.25, dur:.28, vol:.50},
    {k:1, w:'sine',     noise:0, f:0, mult:.25, dur:.30, vol:.55},
    {k:1, w:'square',   noise:0, f:0, mult:.25, dur:.34, vol:.40},
    {k:1, w:'sawtooth', noise:0, f:0, mult:.25, dur:.24, vol:.50},
    {k:1, w:'triangle', noise:0, f:0, mult:.25, dur:.18, vol:.50},
    {k:1, w:'sine',     noise:0, f:0, mult:1,   dur:.50, vol:.42},
    {k:1, w:'square',   noise:0, f:0, mult:1,   dur:.50, vol:.35},
    {k:1, w:'triangle', noise:0, f:0, mult:1,   dur:.45, vol:.40},
    {k:1, w:'triangle', noise:0, f:0, mult:1.25,dur:.30, vol:.35},
    {k:1, w:'sawtooth', noise:0, f:0, mult:1,   dur:.62, vol:.28},
    {k:1, w:'sine',     noise:0, f:0, mult:2,   dur:.30, vol:.32},
    {k:1, w:'sine',     noise:0, f:0, mult:1,   dur:.35, vol:.40},
    {k:1, w:'square',   noise:0, f:0, mult:1,   dur:.30, vol:.30},
    {k:1, w:'sawtooth', noise:0, f:0, mult:1,   dur:.30, vol:.32},
    {k:1, w:'sine',     noise:0, f:0, mult:1.8, dur:.30, vol:.30},
    {k:1, w:'sine',     noise:0, f:0, mult:1.4, dur:.28, vol:.32},
    {k:1, w:'square',   noise:0, f:0, mult:1,   dur:.22, vol:.30},
  ];

  // 歌曲：16 分音符为一格，一格 = 60/bpm/4 秒
  const SONG = { bpm:120, steps:16, metro:false, mute:[false,false,false,false], hits:null };
  let playing = false, timer = null, cursor = 0, nextT = 0, sched = [], live = [];
  let wall0 = 0, audio0 = 0;

  function ac(){
    if (!ctx) {
      try {
        const C = window.AudioContext || window.webkitAudioContext; if (!C) return null;
        ctx = new C();
        master = ctx.createGain(); master.gain.value = 1; master.connect(ctx.destination);
      } catch (e) { ctx = null; master = null; return null; }
    }
    try { if (ctx.state === 'suspended') ctx.resume(); } catch (e) {}
    return ctx;
  }
  function keep(g, end){
    live.push([g, end]);
  }
  function burst(a, t, dur, vol, lp, hp){
    const len = Math.max(1, Math.floor(a.sampleRate * dur));
    const buf = a.createBuffer(1, len, a.sampleRate);
    const d = buf.getChannelData(0);
    for (let i = 0; i < len; i++) d[i] = Math.random() * 2 - 1;
    const src = a.createBufferSource(); src.buffer = buf;
    let node = src;
    if (lp) { const f = a.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = lp; node.connect(f); node = f; }
    if (hp) { const f = a.createBiquadFilter(); f.type = 'highpass'; f.frequency.value = hp; node.connect(f); node = f; }
    const g = a.createGain();
    node.connect(g); g.connect(master);
    g.gain.setValueAtTime(vol, t);
    g.gain.exponentialRampToValueAtTime(0.001, t + dur);
    src.start(t); src.stop(t + dur + 0.02);
    keep(g, t + dur + 0.05);
  }
  function osc(a, t, freq, dur, type, vol){
    const o = a.createOscillator(); const g = a.createGain();
    o.type = type; o.frequency.value = freq;
    o.connect(g); g.connect(master);
    g.gain.setValueAtTime(vol, t);
    g.gain.exponentialRampToValueAtTime(0.001, t + dur);
    o.start(t); o.stop(t + dur + 0.02);
    keep(g, t + dur + 0.05);
  }
  // when 传音频时钟上的绝对时刻，调度器把整拍提前 0.15 秒排进 Web Audio，抖动不再累积
  function playVoice(v, r, when){
    const a = ac(); if (!a) return;
    const p = V[v] || V[0];
    const t = (when === undefined || when === null) ? a.currentTime : when;
    const base = p.f ? p.f * (DRUM_PITCH[r] || 1) : (PITCH[r] || 440) * (p.mult || 1);
    if (p.noise) burst(a, t, p.dur, p.vol * (p.k === 0 ? 1 : .7), p.lp || 0, p.hp || 0);
    if (p.k === 1) osc(a, t, base, p.dur, p.w || 'sine', p.vol);
    else if (p.f) osc(a, t, base, p.dur, p.w || 'sine', p.vol * .5);
  }
  function click(t, accent){
    const a = ac(); if (!a) return;
    const o = a.createOscillator(), g = a.createGain();
    o.type = 'sine'; o.frequency.value = accent ? 1320 : 880;
    o.connect(g); g.connect(master);
    g.gain.setValueAtTime(accent ? .34 : .16, t);
    g.gain.exponentialRampToValueAtTime(0.001, t + .06);
    o.start(t); o.stop(t + .08);
    keep(g, t + .1);
  }
  function stepDur(){ return 60 / Math.max(30, SONG.bpm) / 4; }
  function scheduleStep(step, t){
    const list = (SONG.hits && SONG.hits[step]) || [];
    for (const h of list) {
      if (SONG.mute[h[2]]) continue;
      playVoice(h[1], h[0], t);
    }
    if (SONG.metro && step % 4 === 0) click(t, step % 16 === 0);
  }
  function tick(){
    if (!ctx || !playing) return;
    const now = ctx.currentTime;
    // 后台标签页睡过去之后不补放旧音符，直接把时钟接回当下
    if (nextT < now - 0.2) nextT = now + 0.02;
    while (nextT < now + 0.15) {
      scheduleStep(cursor, nextT);
      sched.push([cursor, nextT]);
      nextT += stepDur();
      cursor = (cursor + 1) % SONG.steps;
    }
    if (sched.length > 512) sched = sched.slice(-512);
    if (live.length > 256) live = live.filter(x => x[1] > now);
  }
  function hush(){
    const now = ctx ? ctx.currentTime : 0;
    for (const [g] of live) {
      try { g.gain.cancelScheduledValues(now); g.gain.setValueAtTime(0.0001, now); } catch (e) {}
    }
    live = [];
  }
  function stop(){
    playing = false;
    if (timer) { clearInterval(timer); timer = null; }
    hush();
  }

  // 换歌：bpm|格数|节拍器|静音掩码|step:row:voice:track,...
  window.__bnSong = function(spec){
    try {
      const p = String(spec).split('|');
      SONG.bpm = Math.max(30, parseInt(p[0], 10) || 120);
      SONG.steps = Math.max(1, parseInt(p[1], 10) || 16);
      SONG.metro = p[2] === '1';
      const mm = (p[3] || '0,0,0,0').split(',');
      SONG.mute = [0,1,2,3].map(i => mm[i] === '1');
      const hits = [];
      for (let i = 0; i < SONG.steps; i++) hits.push([]);
      const body = p[4] || '';
      if (body) {
        for (const e of body.split(',')) {
          const a = e.split(':');
          const s = +a[0], r = +a[1], v = +a[2], tk = +a[3];
          if (s >= 0 && s < SONG.steps) hits[s].push([r, v, tk]);
        }
      }
      SONG.hits = hits;
      if (playing && cursor >= SONG.steps) cursor = 0;
      return 1;
    } catch (e) { return 0; }
  };
  window.__bnTempo = function(b){ SONG.bpm = Math.max(30, parseInt(b, 10) || 120); };
  window.__bnMute = function(i, on){ SONG.mute[i] = !!on; };
  window.__bnStart = function(from){
    if (!SONG.hits) return 0;
    const a = ac();
    stop();
    playing = true;
    cursor = Math.max(0, parseInt(from, 10) || 0) % SONG.steps;
    sched = [];
    audio0 = a ? a.currentTime : 0;
    wall0 = performance.now() / 1000;
    nextT = a ? a.currentTime + 0.05 : 0;
    // 没有音频设备时也把运输跑起来：墙钟推播放头，只是不出声
    timer = setInterval(tick, 20);
    if (a) tick();
    return 1;
  };
  window.__bnStop = function(){ stop(); };
  window.__bnPlaying = function(){ return playing ? 1 : 0; };
  // 返回 "格,小节,拍,已播秒,总秒"，播放头由音频时钟推出来，不由 UI 的定时器推
  window.__bnClock = function(){
    if (!playing) return '';
    const dur = stepDur();
    const total = SONG.steps * dur;
    const audioT = ctx ? ctx.currentTime - audio0 : 0;
    // 这台机器没有可用的音频输出（或还没拿到用户手势）时，时钟不会走；
    // 退回墙钟，界面照样能排练，只是听不到声音
    const useT = (ctx && ctx.state === 'running' && audioT > 0.02)
      ? audioT
      : performance.now() / 1000 - wall0;
    let elapsed = useT;
    while (elapsed >= total) elapsed -= total;
    if (elapsed < 0) elapsed = 0;
    const step = Math.floor(elapsed / dur) % SONG.steps;
    const bar = Math.floor(step / 16) + 1;
    const beat = Math.floor((step % 16) / 4) + 1;
    return step + ',' + bar + ',' + beat + ',' + elapsed.toFixed(2) + ',' + total.toFixed(2);
  };
  window.__bnPreview = function(t, r, v){ playVoice(v || 0, r); };
  window.__bnPreviewVoice = function(v){ playVoice(v, 4); };
  window.__bnClick = function(){ const a = ac(); if (a) click(a.currentTime, false); };
  window.__bnResume = function(){ ac(); };
})();
