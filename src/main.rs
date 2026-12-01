use dioxus::prelude::*;

mod midi;

const CSS: &str = r#"
:root {
  --bg: #f7f5ee;
  --paper: #efeae0;
  --ink: #1a1917;
  --muted: #6d6860;
  --card: #ffffff;
  --clay: #c15f3c;
  --clay-soft: #f3e2d8;
  --sage: #5e8c6a;
  --slate: #6b7c93;
  --ochre: #c9a227;
  --rose: #c96a5a;
}
* { box-sizing: border-box; margin: 0; padding: 0; font-weight: 400; -webkit-tap-highlight-color: transparent; }
html, body { height: 100%; }
body {
  background: var(--bg);
  color: var(--ink);
  font-family: "Inter", "Noto Sans CJK SC", "PingFang SC", sans-serif;
  overflow: hidden;
  -webkit-font-smoothing: antialiased;
}
.serif { font-family: "Noto Serif CJK SC", "Songti SC", Georgia, serif; }
.stage { height: 100vh; width: 100vw; display: flex; align-items: center; justify-content: center; background: var(--bg); }
.phone {
  position: relative; width: 100%; max-width: 460px; height: 100%; max-height: 940px;
  background: var(--bg); display: flex; flex-direction: column; overflow: hidden;
}
@media (min-width: 720px) { .phone { height: 94vh; } }
.scroll { flex: 1; overflow-y: auto; overflow-x: hidden; scrollbar-width: none; padding-bottom: 76px; }
.scroll::-webkit-scrollbar { display: none; }

.card { background: var(--card); border-radius: 14px; }
button { appearance: none; -webkit-appearance: none; border: 0; background: none; color: inherit; font: inherit; cursor: pointer; }
.btn {
  font-family: inherit; font-size: 13px; border-radius: 999px;
  background: var(--clay); color: #fff; letter-spacing: .3px; cursor: pointer;
}
.btn:active { opacity: .86; }

/* 首页 · 克劳德式极简 */
.c-home { padding: 18px 22px 10px; }
.brand { display: flex; align-items: center; gap: 9px; }
.brand .mark {
  width: 26px; height: 26px; border-radius: 7px; background: var(--clay); color: #fff;
  display: flex; align-items: center; justify-content: center; font-size: 12px;
}
.brand .wm { font-size: 12px; color: var(--muted); letter-spacing: .6px; }
.brand .spacer { flex: 1; }
.brand .coin { font-size: 11px; color: var(--muted); background: var(--paper); padding: 5px 10px; border-radius: 999px; }
.greet { margin-top: 36px; }
.greet .h { font-size: 30px; line-height: 1.3; letter-spacing: .5px; }
.greet .sub { font-size: 12.5px; color: var(--muted); margin-top: 12px; line-height: 1.7; }
.composer {
  margin-top: 24px; background: var(--card); border-radius: 16px;
  padding: 16px 15px 12px; transition: box-shadow .2s;
}
.composer .ph { font-size: 13px; color: #a8a29a; line-height: 1.7; min-height: 44px; }
.composer .row { display: flex; align-items: center; justify-content: space-between; margin-top: 8px; }
.composer .tag { font-size: 11px; color: var(--muted); background: var(--paper); padding: 5px 10px; border-radius: 999px; }
.composer .send {
  width: 34px; height: 34px; border-radius: 50%; background: var(--clay); color: #fff;
  display: flex; align-items: center; justify-content: center; font-size: 15px;
}
.composer .send:active { opacity: .86; }
.chips { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
.chip { font-size: 12px; color: #3d3a35; background: var(--paper); padding: 8px 13px; border-radius: 999px; cursor: pointer; }
.chip:active { background: var(--clay-soft); }
.recent { margin-top: 26px; }
.sec-label { font-size: 11px; color: #9b948a; letter-spacing: 1.4px; margin-bottom: 4px; }
.rrow { display: flex; align-items: center; gap: 12px; padding: 12px 2px; cursor: pointer; }
.rrow .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--clay); flex: 0 0 auto; }
.rrow .rt { flex: 1; min-width: 0; }
.rrow .rt .t { font-size: 14px; }
.rrow .rt .s { font-size: 11px; color: var(--muted); margin-top: 4px; }
.rrow .arrow { font-size: 13px; color: #b9b2a6; }
.rrow:active { opacity: .7; }
.progress-line { margin: 18px 2px 0; font-size: 11.5px; color: var(--muted); line-height: 1.7; }
.progress-line b { color: var(--clay); }
.progress-line .track { height: 3px; background: #e6e0d3; border-radius: 3px; margin-top: 9px; }
.progress-line .track i { display: block; height: 3px; background: var(--clay); border-radius: 3px; }

/* 写曲子 */
.studio-top { display: flex; align-items: center; gap: 8px; padding: 12px 14px; background: var(--card); }
.studio-top .len { flex: 1; min-width: 0; letter-spacing: .3px; }
.studio-top .len-a { font-size: 12px; white-space: nowrap; }
.studio-top .len-b { font-size: 9.5px; color: var(--muted); margin-top: 1px; white-space: nowrap; font-variant-numeric: tabular-nums; }
.tool {
  width: 34px; height: 34px; border-radius: 9px; background: var(--paper);
  display: flex; align-items: center; justify-content: center; font-size: 12px; cursor: pointer; color: var(--muted);
}
.tool.on { background: var(--clay-soft); color: var(--clay); }
.track-tabs { display: flex; gap: 8px; padding: 14px 14px 4px; }
.track-tab {
  flex: 1; background: var(--paper); border-radius: 999px; padding: 8px 0;
  font-size: 11.5px; text-align: center; cursor: pointer; color: var(--muted); letter-spacing: .3px;
}
.track-tab { position: relative; padding-right: 14px; }
.track-tab.on { color: #fff; }
.tab-dot {
  position: absolute; right: 8px; top: 50%; width: 7px; height: 7px; margin-top: -3.5px;
  border-radius: 50%; background: var(--muted); opacity: .35;
}
.tab-dot.on { background: var(--clay); opacity: 1; }
.grid-scroll { overflow-x: auto; overflow-y: hidden; padding: 10px 14px 0; }
.grid-box { min-width: 0; }
.grid-head { display: grid; grid-template-columns: 34px repeat(16, 1fr); gap: 3px; margin-bottom: 4px; }
.grid-head .no { font-size: 9px; color: #b3aca0; text-align: center; cursor: pointer; }
.grid-row { display: grid; grid-template-columns: 34px repeat(16, 1fr); gap: 3px; margin-bottom: 3px; }
.rowlab { font-size: 10px; color: var(--muted); display: flex; align-items: center; }
.cell { height: 24px; background: var(--paper); border-radius: 3px; cursor: pointer; }
.cell.on { }
.cell.now { background: #f0c3ae; }
.hint-card { margin: 14px; padding: 15px; }
.hint-card .h { font-size: 13px; }
.hint-card .b { font-size: 11.5px; color: var(--muted); line-height: 1.9; margin-top: 7px; }
.hint-card .sa { display: inline-block; margin-top: 10px; font-size: 11.5px; color: var(--clay); }
.tone-card { margin: 0 14px 10px; padding: 14px; background: var(--card); border-radius: 14px; }
.tone-card .h { font-size: 13px; }
.tone-row { display: flex; gap: 7px; margin-top: 12px; }
.tone { flex: 1; padding: 9px 8px; box-sizing: border-box; border-radius: 10px; color: #fff; }
.tone .el { font-size: 14px; }
.tone .nm { font-size: 10px; color: rgba(255,255,255,.82); margin-top: 4px; }
.tone.a { background: var(--rose); } .tone.b { background: var(--slate); }
.tone.c { background: var(--sage); } .tone.d { background: var(--ochre); }
.studio-bottom {
  display: flex; align-items: center; gap: 14px; padding: 12px 18px 14px; background: var(--card);
}
.bpm { font-size: 11px; color: var(--muted); }
.play-big {
  width: 46px; height: 46px; border-radius: 50%; background: var(--clay); color: #fff;
  display: flex; align-items: center; justify-content: center; font-size: 15px; cursor: pointer;
}
.play-big:active { opacity: .86; }

/* 学写歌 */
.page-head { padding: 24px 22px 14px; }
.page-head h2 { font-size: 26px; letter-spacing: .5px; line-height: 1.3; }
.page-head p { font-size: 11.5px; color: var(--muted); margin-top: 8px; }
.lesson {
  display: flex; align-items: center; gap: 13px; margin: 0 18px 9px; padding: 14px;
  background: var(--card); border-radius: 12px; cursor: pointer;
}
.lesson .idx {
  width: 34px; height: 34px; border-radius: 8px; display: flex; align-items: center;
  justify-content: center; font-size: 11px; background: var(--paper); color: var(--muted);
}
.lesson .l-info { flex: 1; min-width: 0; }
.lesson .l-info .t { font-size: 13.5px; }
.lesson .l-info .s { font-size: 11px; color: var(--muted); margin-top: 4px; }
.lesson .state { font-size: 10px; padding: 4px 9px; border-radius: 999px; background: var(--paper); color: var(--muted); }
.lesson .state.done { background: var(--clay-soft); color: var(--clay); }
.lesson .state.now { background: var(--clay); color: #fff; }
.lesson:active { opacity: .78; }

/* 乐队 */
.band-stage {
  margin: 14px 18px; padding: 20px 12px 16px; background: var(--paper); border-radius: 16px;
}
.performers { display: flex; align-items: flex-end; justify-content: space-around; }
.performer { text-align: center; }
.performer img { width: 74px; height: 74px; object-fit: contain; }
.performer .nm { font-size: 10px; color: var(--ink); margin-top: 8px; letter-spacing: .3px; }
.performer.active img { animation: bounce .45s steps(2, end) infinite alternate; }
.performer.quiet { opacity: .45; }
.performer.quiet img { filter: grayscale(1); }
@keyframes bounce { from { transform: translateY(0) } to { transform: translateY(-8px) } }
.band-song { margin: 0 18px; padding: 16px; background: var(--card); border-radius: 14px; }
.band-song .t { font-size: 14.5px; }
.band-song .s { font-size: 11px; color: var(--muted); margin-top: 5px; }
.wave { display: flex; align-items: flex-end; gap: 4px; height: 46px; margin-top: 16px; }
.wave i { flex: 1; background: #ded6c6; border-radius: 2px 2px 0 0; }
.band-ctrl { display: flex; align-items: center; justify-content: center; margin: 18px 0 2px; }

/* 底栏 */
.bottom-nav { display: flex; background: var(--card); padding: 9px 8px calc(11px + env(safe-area-inset-bottom)); }
.nav-item { flex: 1; text-align: center; color: #a29a8e; font-size: 10.5px; cursor: pointer; padding: 2px 0; }
.nav-item .g { display: block; font-size: 15px; margin-bottom: 5px; }
.nav-item.active { color: var(--clay); }

/* 弹层 */
.mask { position: absolute; inset: 0; background: rgba(26,25,23,.4); z-index: 30; display: flex; align-items: flex-end; }
.sheet {
  width: 100%; background: var(--bg); border-radius: 22px 22px 0 0;
  padding: 16px 20px calc(22px + env(safe-area-inset-bottom));
}
.sheet .grab { width: 40px; height: 5px; border-radius: 5px; background: #d8d1c4; margin: 0 auto 18px; }
.sheet h3 { font-size: 20px; letter-spacing: .3px; }
.sheet .sub { font-size: 11px; color: var(--muted); margin-top: 6px; }
.sheet .body { font-size: 12px; line-height: 2; color: var(--muted); margin-top: 14px; }
.sheet .cta { width: 100%; height: 48px; margin-top: 20px; font-size: 13px; }
.toast {
  position: absolute; left: 50%; top: 64px; transform: translateX(-50%); z-index: 40;
  background: var(--ink); color: #f3ede2; font-size: 11.5px; padding: 9px 15px; border-radius: 999px;
  letter-spacing: .3px;
}


/* 作品库 */
.lib-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; padding: 4px 18px 10px; }
.newcard {
  background: var(--paper); border-radius: 14px; padding: 16px 14px; cursor: pointer;
  display: flex; flex-direction: column; justify-content: center; min-height: 168px;
}
.newcard .plus { font-size: 26px; color: var(--clay); }
.newcard .nt { font-size: 13px; margin-top: 10px; }
.newcard .ns { font-size: 10.5px; color: var(--muted); margin-top: 4px; }
.work { background: var(--card); border-radius: 14px; padding: 10px 10px 12px; }
.work .cover { height: 104px; border-radius: 10px; display: flex; align-items: center; justify-content: center; }
.work .cover img { width: 66px; height: 66px; object-fit: contain; }
.work .wt { font-size: 12.5px; margin-top: 9px; }
.work .ws { font-size: 10px; color: var(--muted); margin-top: 3px; line-height: 1.5; }
.work .wrow { display: flex; align-items: center; justify-content: space-between; margin-top: 10px; }
.play-pill { font-size: 10px; color: #fff; background: var(--clay); padding: 5px 11px; border-radius: 999px; cursor: pointer; }
.work .more { color: #b9b2a6; font-size: 13px; cursor: pointer; }


/* 四轨全景 */
.lanes { padding: 14px 14px 0; }
.lane-wrap { margin-bottom: 12px; }
.lane-wrap.muted { opacity: .4; }
.lane-name { font-size: 10.5px; color: var(--muted); margin-bottom: 6px; }
.lane { display: flex; gap: 3px; }
.lane-cell { flex: 1; height: 30px; border-radius: 3px; background: var(--paper); cursor: pointer; }
.lane-cell.now { background: #f0c3ae; }
.lane-cell.hit.now { filter: brightness(.92); }


/* 抽屉 */
.chord-list { margin-top: 14px; }
.chord-row { padding: 13px 14px; background: var(--card); border-radius: 12px; margin-bottom: 9px; cursor: pointer; }
.chord-row:active { opacity: .8; }
.chord-row .ch-t { font-size: 13.5px; }
.chord-row .ch-d { font-size: 10.5px; color: var(--muted); margin-top: 4px; letter-spacing: .3px; }
.chord-row .ch-b { display: flex; gap: 3px; margin-top: 10px; }
.chord-row .ch-block { flex: 1; height: 5px; border-radius: 3px; }
.set-label { font-size: 10.5px; color: var(--muted); margin: 18px 0 8px; letter-spacing: .5px; }
.set-row { display: flex; gap: 8px; }
.set-chip {
  flex: 1; text-align: center; padding: 10px 0; background: var(--card); border-radius: 10px;
  font-size: 12px; cursor: pointer;
}
.set-chip.on { background: var(--clay); color: #fff; }
.sheet-close { width: 100%; height: 46px; margin-top: 24px; display: flex; align-items: center; justify-content: center; }


/* 乐队 · 缩略与拖动 */
.mini { margin-top: 4px; }
.mini-row { display: flex; align-items: center; gap: 8px; margin-bottom: 7px; }
.mini-name { width: 46px; font-size: 10px; color: var(--muted); }
.mini-map { flex: 1; display: flex; gap: 3px; }
.mini-cell { flex: 1; height: 9px; border-radius: 2px; background: var(--paper); }
.mini-cell.now { background: #f0c3ae; }
.seek { margin-top: 12px; }
.seek input { width: 100%; accent-color: #c15f3c; height: 18px; }
.time-row { display: flex; justify-content: space-between; margin-top: 2px; }
.time-row .tm { font-size: 10px; color: #a8a29a; }
.transport { display: flex; align-items: center; gap: 12px; margin-top: 14px; }
.play-circle {
  width: 44px; height: 44px; border-radius: 50%; background: var(--clay); color: #fff;
  display: flex; align-items: center; justify-content: center; font-size: 14px; flex: 0 0 auto;
}
.tinfo { flex: 1; min-width: 0; }
.tinfo .tt { font-size: 12.5px; }
.tinfo .ts { font-size: 10.5px; color: var(--muted); margin-top: 4px; }
.dots { color: #b9b2a6; font-size: 15px; }


.chord-quick { margin: 0 14px 14px; padding: 15px; background: var(--card); border-radius: 14px; }
.chord-quick .h { font-size: 13px; }
.cq-row { display: flex; gap: 8px; margin-top: 12px; }
.cq-chip { flex: 1; text-align: center; padding: 10px 0; background: var(--paper); border-radius: 999px; font-size: 11.5px; cursor: pointer; }
.cq-chip:active { background: var(--clay-soft); }
.cq-note { font-size: 10.5px; color: var(--muted); margin-top: 10px; line-height: 1.6; }


/* 音色库 */
.voice-grid { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 8px; margin-top: 14px; }
.voice-chip { background: var(--card); border-radius: 10px; padding: 11px 9px; cursor: pointer; }
.voice-chip.on { background: var(--clay); color: #fff; }
.voice-chip .vn { font-size: 12px; }
.voice-chip .va { font-size: 9.5px; color: var(--muted); margin-top: 4px; }
.voice-chip.on .va { color: rgba(255,255,255,.8); }

h1,h2,h3,h4,h5,h6,b,strong,th,em { font-weight: 400 !important; }
"#;

#[derive(Clone, Copy, PartialEq)]
enum StudioSheet {
    Chords,
    Voice,
    Settings,
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Home,
    Library,
    Studio,
    Course,
    Band,
}

#[derive(Clone, Copy, PartialEq)]
enum Track {
    Drum,
    Bass,
    Chord,
    Melody,
}

impl Track {
    fn name(self) -> &'static str {
        match self {
            Track::Drum => "氦 He",
            Track::Bass => "碳 C",
            Track::Chord => "氧 O",
            Track::Melody => "氢 H",
        }
    }
    fn color(self) -> &'static str {
        match self {
            Track::Drum => "#c96a5a",
            Track::Bass => "#6b7c93",
            Track::Chord => "#5e8c6a",
            Track::Melody => "#c9a227",
        }
    }
    fn rows(self) -> Vec<&'static str> {
        match self {
            Track::Drum => vec!["镲", "踩镲", "军鼓", "底鼓"],
            _ => vec!["C", "B", "A", "G", "F", "E", "D", "C"],
        }
    }
}

const VOICES: [(&str, &str, u8); 24] = [
    ("小鼓", "兔子 氦氦", 0), ("军鼓", "兔子 氦氦", 0), ("木鱼", "兔子 氦氦", 0),
    ("铃鼓", "兔子 氦氦", 0), ("沙锤", "兔子 氦氦", 0), ("大鼓", "兔子 氦氦", 0),
    ("低音提琴", "猴子 碳碳", 1), ("合成贝斯", "猴子 碳碳", 1), ("木贝斯", "猴子 碳碳", 1),
    ("大管", "猴子 碳碳", 1), ("电贝斯", "猴子 碳碳", 1), ("拨弦贝斯", "猴子 碳碳", 1),
    ("钢琴", "小狗 氧氧", 2), ("风琴", "小狗 氧氧", 2), ("竖琴", "小狗 氧氧", 2),
    ("尤克里里", "小狗 氧氧", 2), ("合成铺底", "小狗 氧氧", 2), ("八音盒", "小狗 氧氧", 2),
    ("长笛", "小猫 氢氢", 3), ("口琴", "小猫 氢氢", 3), ("小号", "小猫 氢氢", 3),
    ("铃铛", "小猫 氢氢", 3), ("口哨", "小猫 氢氢", 3), ("电子 Lead", "小猫 氢氢", 3),
];

#[derive(Clone, PartialEq)]
struct TrackGrid {
    track: Track,
    cells: Vec<Vec<bool>>,
    voice: usize,
}

fn initial_tracks() -> Vec<TrackGrid> {
    let mut out = Vec::new();
    for t in [Track::Drum, Track::Bass, Track::Chord, Track::Melody] {
        let rows = t.rows().len();
        let mut cells = vec![vec![false; 16]; rows];
        match t {
            Track::Drum => {
                for s in [0usize, 4, 8, 12] {
                    cells[3][s] = true;
                }
                for s in [2usize, 6, 10, 14] {
                    cells[2][s] = true;
                }
                for s in [1usize, 3, 5, 7, 9, 11, 13, 15] {
                    cells[1][s] = true;
                }
            }
            Track::Bass => {
                for s in [0usize, 4, 8, 12] {
                    cells[7][s] = true;
                }
                for s in [2usize, 6, 10, 14] {
                    cells[6][s] = true;
                }
            }
            Track::Chord => {
                for s in [0usize, 8] {
                    for r in [3usize, 4, 5] {
                        cells[r][s] = true;
                    }
                }
                for s in [4usize, 12] {
                    for r in [1usize, 2, 3] {
                        cells[r][s] = true;
                    }
                }
            }
            Track::Melody => {
                for (s, r) in [(0usize, 6usize), (2, 5), (4, 4), (6, 3), (8, 4), (10, 5), (12, 6), (14, 7)] {
                    cells[r][s] = true;
                }
            }
        }
        let voice = match t {
            Track::Drum => 0,
            Track::Bass => 6,
            Track::Chord => 12,
            Track::Melody => 18,
        };
        out.push(TrackGrid { track: t, cells, voice });
    }
    out
}

static BAND_IMG: once_cell::sync::Lazy<Vec<String>> = once_cell::sync::Lazy::new(|| {
    use base64::Engine;
    let raw: [&[u8]; 4] = [
        include_bytes!("../assets/band/rabbit-line-cut.png"),
        include_bytes!("../assets/band/monkey-line-cut.png"),
        include_bytes!("../assets/band/dog-line-cut.png"),
        include_bytes!("../assets/band/cat-line-cut.png"),
    ];
    raw.iter()
        .map(|b| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
        .collect()
});

fn band_img(i: usize) -> String {
    BAND_IMG[i % BAND_IMG.len()].clone()
}


/// 一格是 16 分音符：120 BPM 时一格 0.125 秒
fn step_secs(bpm: u32) -> f64 {
    60.0 / bpm.max(30) as f64 / 4.0
}

fn song_secs(steps: usize, bpm: u32) -> f64 {
    steps as f64 * step_secs(bpm)
}

fn mmss(secs: f64) -> String {
    let total = secs.round().max(0.0) as u32;
    format!("{:02}:{:02}", total / 60, total % 60)
}

fn bar_of(step: usize) -> usize {
    step / 16 + 1
}

fn beat_of(step: usize) -> usize {
    (step % 16) / 4 + 1
}

/// 交给前端调度器的谱面：bpm|格数|节拍器|静音掩码|step:row:voice:track,...
fn song_spec(tracks: &[TrackGrid], bpm: u32, steps: usize, metro: bool, mutes: &[bool]) -> String {
    use std::fmt::Write as _;
    let mut events = String::new();
    for (ti, tr) in tracks.iter().enumerate() {
        let cols = tr.cells.first().map(|r| r.len()).unwrap_or(0).min(steps);
        for (ri, line) in tr.cells.iter().enumerate() {
            for (si, on) in line.iter().enumerate().take(cols) {
                if !on {
                    continue;
                }
                if !events.is_empty() {
                    events.push(',');
                }
                let _ = write!(events, "{si}:{ri}:{v}:{ti}", v = tr.voice);
            }
        }
    }
    let mask: String = mutes.iter().map(|m| if *m { '1' } else { '0' }).collect();
    format!(
        "{bpm}|{steps}|{}|{}|{}",
        if metro { 1 } else { 0 },
        mask,
        events
    )
}

// 行 → MIDI 音高：row0 = C5(72)，往下是 B4 A4 G4 F4 E4 D4 C4，和音频引擎的 PITCH 表一一对应
const MELODY_PITCH: [u8; 8] = [72, 71, 69, 67, 65, 64, 62, 60];
// 镲 / 踩镲 / 军鼓 / 底鼓，走 GM 打击乐通道
const DRUM_PITCH_MIDI: [u8; 8] = [49, 42, 38, 36, 36, 36, 36, 36];
const VOICE_PROGRAM: [u8; 24] = [
    0, 0, 0, 0, 0, 0, // 打击（走通道 10，这里的值不用）
    32, 38, 32, 32, 33, 34, // 贝斯：低音提琴 / 合成 / 木 / 大管 / 电 / 拨弦
    0, 16, 46, 24, 88, 10, // 和弦：钢琴 / 风琴 / 竖琴 / 吉他 / 铺底 / 八音盒
    73, 22, 56, 9, 73, 81, // 旋律：长笛 / 口琴 / 小号 / 钟琴 / 口哨 / Lead
];

fn midi_bytes(tracks: &[TrackGrid], bpm: u32, steps: usize) -> Vec<u8> {
    let mut lanes = Vec::new();
    for tr in tracks.iter() {
        let is_drum = matches!(tr.track, Track::Drum);
        let channel = match tr.track {
            Track::Drum => 9,
            Track::Bass => 0,
            Track::Chord => 1,
            Track::Melody => 2,
        };
        lanes.push(midi::Lane {
            name: tr.track.name().to_string(),
            channel,
            is_drum,
            program: VOICE_PROGRAM.get(tr.voice).copied().unwrap_or(0),
            pitches: if is_drum { DRUM_PITCH_MIDI } else { MELODY_PITCH },
            rows: tr.cells.len().min(8),
            cells: tr.cells.clone(),
        });
    }
    midi::render(bpm, steps, &lanes)
}

/// 桌面写进 ~/Downloads，Web 触发浏览器下载；返回给用户看的提示和可选的下载脚本
fn export_midi(tracks: &[TrackGrid], bpm: u32, steps: usize) -> (String, Option<String>) {
    let bytes = midi_bytes(tracks, bpm, steps);
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::io::Write as _;
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let downloads = std::path::Path::new(&home).join("Downloads");
        let dir = if downloads.is_dir() {
            downloads
        } else {
            std::path::PathBuf::from(".")
        };
        let path = dir.join("elemental-scale.mid");
        return match std::fs::File::create(&path).and_then(|mut f| f.write_all(&bytes)) {
            Ok(_) => (format!("已导出 {}", path.display()), None),
            Err(e) => (format!("导出失败：{e}"), None),
        };
    }
    #[cfg(target_arch = "wasm32")]
    {
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let js = format!(
            "(function(){{const a=document.createElement('a');a.href='data:audio/midi;base64,{b64}';a.download='elemental-scale.mid';document.body.appendChild(a);a.click();a.remove();}})()"
        );
        ("已导出 elemental-scale.mid".to_string(), Some(js))
    }
}

const AUDIO_JS: &str = include_str!("audio.js");


async fn sleep_ms(ms: u64) {
    #[cfg(target_arch = "wasm32")]
    gloo_timers::future::TimeoutFuture::new(ms as u32).await;
    #[cfg(not(target_arch = "wasm32"))]
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // --export-midi out.mid：不开窗口，直接把默认谱子渲染成 MIDI，方便脚本核对
        if let Some(i) = std::env::args().position(|a| a == "--export-midi") {
            let path = std::env::args()
                .nth(i + 1)
                .unwrap_or_else(|| "elemental-scale.mid".to_string());
            match std::fs::write(&path, midi_bytes(&initial_tracks(), 120, 16)) {
                Ok(_) => {
                    println!(
                        "已写入 {path}：4 轨 / 16 格 / 120 BPM / {:.2} 秒",
                        song_secs(16, 120)
                    );
                    return;
                }
                Err(e) => {
                    eprintln!("写入失败：{e}");
                    std::process::exit(1);
                }
            }
        }
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        let cfg = Config::new().with_window(
            WindowBuilder::new()
                .with_title("元素音阶 · 像素原型")
                .with_inner_size(LogicalSize::new(420.0, 820.0)),
        );
        // muda 只在桌面平台导出，Android / iOS 没有菜单 API
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let cfg = cfg.with_menu(Option::<dioxus::desktop::muda::Menu>::None);
        dioxus::LaunchBuilder::desktop().with_cfg(cfg).launch(App);
    }
    #[cfg(target_arch = "wasm32")]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let boot = std::env::var("START_SCREEN").unwrap_or_default();
    let screen = use_signal(move || match boot.as_str() {
        "library" => Screen::Library,
        "studio" => Screen::Studio,
        "course" => Screen::Course,
        "band" => Screen::Band,
        _ => Screen::Home,
    });
    let tracks = use_signal(initial_tracks);
    let sel = use_signal(|| 0usize);
    let playing = use_signal(|| {
        std::env::var("START_PLAY")
            .map(|v| !v.is_empty())
            .unwrap_or(false)
    });
    let mut step = use_signal(|| 0usize);
    let lesson = use_signal(|| None::<usize>);
    let member = use_signal(|| false);
    let metro = use_signal(|| false);
    let history = use_signal(|| vec![initial_tracks()]);
    let hpos = use_signal(|| 0usize);
    let mut toast = use_signal(|| None::<String>);
    let boots = std::env::var("START_SHEET").unwrap_or_default();
    let sheet = use_signal(move || match boots.as_str() {
        "chords" => Some(StudioSheet::Chords),
        "voice" => Some(StudioSheet::Voice),
        "settings" => Some(StudioSheet::Settings),
        _ => None,
    });
    let view_all = use_signal(|| std::env::var("START_ALL").map(|v| !v.is_empty()).unwrap_or(false));
    let len = use_signal(|| 16usize);
    let bpm = use_signal(|| 120u32);
    let mutes = use_signal(|| vec![false; 4]);

    // 谱面一改就推给前端调度器；播放中改格子也不会打断正在跑的时钟
    use_effect(move || {
        let spec = song_spec(&tracks.read(), bpm(), len(), metro(), &mutes.read());
        spawn(async move {
            let js = format!("window.__bnSong && window.__bnSong({spec:?})");
            let _ = document::eval(&js).await;
        });
    });

    // 运输控制：只跟着 playing 走，播放头更新不会重启时钟
    use_effect(move || {
        let on = playing();
        let from = *step.peek();
        spawn(async move {
            if on {
                let js = format!("window.__bnStart && window.__bnStart({from})");
                let _ = document::eval(&js).await;
            } else {
                let _ = document::eval("window.__bnStop && window.__bnStop()").await;
            }
        });
    });

    use_future(move || async move {
        let _ = document::eval(AUDIO_JS).await;
        // 脚本注入是异步的，挂载时先补一次谱面，避免首个 effect 抢跑
        let spec = song_spec(
            tracks.peek().as_slice(),
            *bpm.peek(),
            *len.peek(),
            *metro.peek(),
            mutes.peek().as_slice(),
        );
        let _ = document::eval(&format!("window.__bnSong && window.__bnSong({spec:?})")).await;
        if *playing.peek() {
            let _ = document::eval("window.__bnStart && window.__bnStart(0)").await;
        }
        loop {
            sleep_ms(60).await;
            if !*playing.peek() {
                continue;
            }
            // 自愈：脚本还没就绪、或上下文被系统挂起过，重新拉一次时钟。
            // recv 通道是唯一可靠的取值方式（eval 的 join 值在 WebKit 下恒为 null）。
            let mut alive = document::eval("dioxus.send(window.__bnPlaying ? window.__bnPlaying() : false)");
            if let Ok(false) = alive.recv::<bool>().await {
                let from = *step.peek();
                let _ = document::eval(&format!("window.__bnStart && window.__bnStart({from})")).await;
            }
            // 播放头由音频时钟回报，Rust 只负责把格子染上色
            let mut clk = document::eval("dioxus.send(window.__bnClock ? window.__bnClock() : '')");
            if let Ok(s) = clk.recv::<String>().await {
                if let Some(n) = s.split(',').next().and_then(|x| x.parse::<usize>().ok()) {
                    if *step.peek() != n {
                        step.set(n);
                    }
                }
            }
        }
    });

    let mut _toast_for = move |msg: &str| {
        let m = msg.to_string();
        toast.set(Some(m));
        spawn(async move {
            sleep_ms(1800).await;
            toast.set(None);
        });
    };

    let cur = screen();

    rsx! {
        style { dangerous_inner_html: CSS }
        div { class: "stage",
            div { class: "phone",
                if let Some(msg) = toast() { div { class: "toast", "{msg}" } }

                div { class: "scroll",
                    match cur {
                        Screen::Home => rsx! { {home_view(screen, member)} },
                        Screen::Library => rsx! { {library_view(screen)} },
                        Screen::Studio => rsx! { {studio_view(tracks, sel, playing, step, history, hpos, metro, view_all, sheet, len, mutes, bpm)} },
                        Screen::Course => rsx! { {course_view(lesson)} },
                        Screen::Band => rsx! { {band_view(tracks, playing, step, bpm, len, mutes)} },
                    }
                }

                if cur == Screen::Studio { {studio_bar(playing, step, bpm, len)} }
                {bottom_nav(screen)}

                if let Some(i) = lesson() {
                    {lesson_sheet(i, lesson, screen)}
                }
                if sheet().is_some() && cur == Screen::Studio {
                    {studio_sheet(sheet, sel, tracks, history, hpos, len, bpm, toast, member, step)}
                }
            }
        }
    }
}

fn home_view(mut screen: Signal<Screen>, member: Signal<bool>) -> Element {
    let hour = 14;
    let greeting = if hour < 11 { "早上好" } else if hour < 18 { "下午好" } else { "晚上好" };
    rsx! {
        div { class: "c-home",
            div { class: "brand",
                div { class: "mark", "♪" }
                div { class: "wm", "元素音阶" }
                div { class: "spacer" }
                div { class: "coin", "◉ 159" }
            }

            div { class: "greet",
                div { class: "h serif", "{greeting}，作曲家" }
                div { class: "sub",
                    if member() { "会员 · 单曲可写到 160 小节，四个元素随时待命。" } else { "今天想先写点什么？从一段 4 小节的旋律开始就很好。" }
                }
            }

            div { class: "composer",
                div { class: "ph", "描述你想写的曲子，比如「下雨天的 8 小节旋律」…" }
                div { class: "row",
                    div { class: "tag", "♪ 1 小节 · 16 格" }
                    div { class: "send", onclick: move |_| screen.set(Screen::Studio), "↑" }
                }
            }

            div { class: "chips",
                div { class: "chip", onclick: move |_| screen.set(Screen::Course), "接着上第 3 课 · 节奏与拍子" }
                div { class: "chip", onclick: move |_| screen.set(Screen::Studio), "写一段雨夜旋律" }
                div { class: "chip", onclick: move |_| screen.set(Screen::Band), "和乐队合奏一次" }
            }

            div { class: "recent",
                div { class: "sec-label", "最近" }
                div { class: "rrow", onclick: move |_| screen.set(Screen::Studio),
                    div { class: "dot" }
                    div { class: "rt",
                        div { class: "t", "我的作业 · H₂O" }
                        div { class: "s", "1 小节 · 16 格 · 120 BPM" }
                    }
                    div { class: "arrow", "›" }
                }
                div { class: "rrow", onclick: move |_| screen.set(Screen::Course),
                    div { class: "dot", style: "background:#c9a227" }
                    div { class: "rt",
                        div { class: "t", "第 3 课 · 节奏与拍子" }
                        div { class: "s", "进行中 · 还剩 2 个练习" }
                    }
                    div { class: "arrow", "›" }
                }
            }

            div { class: "progress-line",
                "距离下一枚元素币还差 " b { "4 小节" } "；本周已写 12 小节。"
                div { class: "track", i { style: "width: 38%" } }
            }
        }
    }
}


fn library_view(mut screen: Signal<Screen>) -> Element {
    let works = [
        ("我的作业 · H₂O", "1 小节 · 16 格 · 氦 / 碳 / 氧 / 氢", "#efeae0", 0usize),
        ("彩虹 · Fe", "2 小节 · 氧氧的和弦练习", "#e7efe5", 2usize),
        ("鹅的士科 · Ne", "3 小节 · 未发布草稿", "#f3e2d8", 3usize),
        ("雨夜 · Li", "1 小节 · 只有鼓和贝斯", "#e4e8ee", 1usize),
    ];
    rsx! {
        div { class: "page-head",
            h2 { "自由创作" }
            p { "你的全部作品，点封面就能和乐队一起听" }
        }
        div { class: "lib-grid",
            div { class: "newcard", onclick: move |_| screen.set(Screen::Studio),
                div { class: "plus", "＋" }
                div { class: "nt", "创建新项目" }
                div { class: "ns", "从 4 小节开始" }
            }
            for (t, s, bg, i) in works.iter() {
                div { class: "work",
                    div { class: "cover", style: "background:{bg};",
                        img { src: band_img(*i), alt: "" }
                    }
                    div { class: "wt", "{t}" }
                    div { class: "ws", "{s}" }
                    div { class: "wrow",
                        div { class: "play-pill", onclick: move |_| screen.set(Screen::Band), "▶ PLAY" }
                        div { class: "more", "⋯" }
                    }
                }
            }
        }
    }
}

fn studio_view(
    mut tracks: Signal<Vec<TrackGrid>>,
    mut sel: Signal<usize>,
    mut playing: Signal<bool>,
    mut step: Signal<usize>,
    mut history: Signal<Vec<Vec<TrackGrid>>>,
    mut hpos: Signal<usize>,
    mut metro: Signal<bool>,
    mut view_all: Signal<bool>,
    mut sheet: Signal<Option<StudioSheet>>,
    len: Signal<usize>,
    mut mutes: Signal<Vec<bool>>,
    bpm: Signal<u32>,
) -> Element {
    let idx = sel();
    let bars = (len() / 16).max(1);
    let grid = tracks.read()[idx].clone();
    let rows = grid.cells.len();
    let color = grid.track.color();
    let labels = grid.track.rows();

    rsx! {
        div { class: "studio-top",
            div { class: "len",
                div { class: "len-a", "{bars} 小节" }
                div { class: "len-b", "{len()} 格 · {mmss(song_secs(len(), bpm()))}" }
            }
            div {
                class: "tool",
                onclick: move |_| {
                    if hpos() > 0 {
                        hpos.set(hpos() - 1);
                        let snap = history.read()[hpos()].clone();
                        tracks.set(snap);
                    }
                },
                "↶"
            }
            div {
                class: "tool",
                onclick: move |_| {
                    let n = history.read().len();
                    if hpos() + 1 < n {
                        hpos.set(hpos() + 1);
                        let snap = history.read()[hpos()].clone();
                        tracks.set(snap);
                    }
                },
                "↷"
            }
            div {
                class: if playing() { "tool on" } else { "tool" },
                onclick: move |_| { let p = playing(); playing.set(!p); if p { step.set(0); } },
                if playing() { "❚❚" } else { "▶" }
            }
            div {
                class: if metro() { "tool on" } else { "tool" },
                onclick: move |_| metro.set(!metro()),
                "⏱"
            }
            div {
                class: if view_all() { "tool on" } else { "tool" },
                onclick: move |_| view_all.set(!view_all()),
                "▦"
            }
            div { class: "tool", onclick: move |_| sheet.set(Some(StudioSheet::Voice)), "音" }
            div { class: "tool", onclick: move |_| sheet.set(Some(StudioSheet::Chords)), "♭" }
            div { class: "tool", onclick: move |_| sheet.set(Some(StudioSheet::Settings)), "⛭" }
        }

        if view_all() {
            div { class: "lanes",
                for i in 0..4 {
                    {
                        let t = tracks.read()[i].track;
                        let cs = tracks.read()[i].cells.clone();
                        rsx! {
                            div { class: if mutes.read()[i] { "lane-wrap muted" } else { "lane-wrap" },
                                div { class: "lane-name", "{t.name()}" }
                                div { class: "lane",
                                    for s in 0..len() {
                                        {
                                            let hit = cs.iter().any(|r| r[s]);
                                            let now = playing() && step() == s;
                                            rsx! {
                                                div {
                                                    class: if hit { if now { "lane-cell hit now" } else { "lane-cell hit" } } else if now { "lane-cell now" } else { "lane-cell" },
                                                    style: if hit { format!("background:{};", t.color()) } else { String::new() },
                                                    onclick: move |_| { sel.set(i); },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
        div { class: "track-tabs",
            for i in 0..4 {
                {
                    let t = tracks.read()[i].track;
                    let on = sel() == i;
                    let muted = mutes.read()[i];
                    rsx! {
                        div {
                            class: if on { "track-tab on" } else { "track-tab" },
                            style: if on { format!("background:{};", t.color()) } else { String::new() },
                            onclick: move |_| { sel.set(i); },
                            "{t.name()}"
                            div {
                                class: if muted { "tab-dot on" } else { "tab-dot" },
                                onclick: move |e| { e.stop_propagation(); let m = mutes.read()[i]; mutes.write()[i] = !m; },
                            }
                        }
                    }
                }
            }
        }

        div { class: "grid-scroll",
            div { class: "grid-box", style: if len() > 16 { format!("min-width:{}px;", 60 + len() * 36) } else { "min-width:0;".to_string() },
                div { class: "grid-head",
                    div { class: "rowlab" }
                    for s in 0..len() {
                        div {
                            class: "no",
                            onclick: move |_| {
                                step.set(s);
                                if *playing.peek() {
                                    let js = format!("window.__bnStart && window.__bnStart({s})");
                                    spawn(async move { let _ = document::eval(&js).await; });
                                }
                            },
                            "{s + 1}"
                        }
                    }
                }
                for r in 0..rows {
                    div { class: "grid-row",
                        div { class: "rowlab", "{labels[r]}" }
                        for s in 0..len() {
                            {
                                let on = grid.cells[r][s];
                                let now = playing() && step() == s;
                                rsx! {
                                    div {
                                        class: if on { if now { "cell on now" } else { "cell on" } } else if now { "cell now" } else { "cell" },
                                        style: if on { format!("background:{};", color) } else { String::new() },
                                        onclick: move |_| {
                                            let v = tracks.read()[idx].cells[r][s];
                                            tracks.write()[idx].cells[r][s] = !v;
                                            if !v {
                                                let vv = tracks.peek()[idx].voice;
                                                let js = format!("window.__bnPreview && window.__bnPreview({}, {}, {})", idx, r, vv);
                                                spawn(async move { let _ = document::eval(&js).await; });
                                            }
                                            let snap = tracks.read().clone();
                                            let len = {
                                                let mut h = history.write();
                                                let keep = hpos() + 1;
                                                h.truncate(keep);
                                                h.push(snap);
                                                h.len()
                                            };
                                            hpos.set(len - 1);
                                        },
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        }

        div { class: "card hint-card",
            div { class: "h", "写作小技巧 · C 让旋律重复" }
            div { class: "b", "把同一段音符再放一遍，听众会立刻记住它。第 1-4 小节写一遍，第 5-8 小节原样重复即可。" }
            div { class: "sa", "应用到创作台 →" }
        }

        div { class: "card chord-quick",
            div { class: "h", "和弦进行 · 一键铺满和弦轨" }
            div { class: "cq-row",
                div { class: "cq-chip", onclick: move |_| sheet.set(Some(StudioSheet::Chords)), "卡农" }
                div { class: "cq-chip", onclick: move |_| sheet.set(Some(StudioSheet::Chords)), "50 年代" }
                div { class: "cq-chip", onclick: move |_| sheet.set(Some(StudioSheet::Chords)), "伤感" }
            }
            div { class: "cq-note", "点开可以看完整级数，写进去之后每个格子都能再改" }
        }

    }
}


fn studio_bar(mut playing: Signal<bool>, mut step: Signal<usize>, bpm: Signal<u32>, len: Signal<usize>) -> Element {
    let bars = (len() / 16).max(1);
    rsx! {
        div { class: "studio-bottom",
            div { class: "bpm", "{bpm()} BPM · {mmss(song_secs(len(), bpm()))}" }
            div {
                class: "play-big",
                onclick: move |_| {
                    let p = playing();
                    playing.set(!p);
                    if p { step.set(0); }
                },
                if playing() { "❚❚" } else { "▶" }
            }
            div { class: "bpm", "第 {bar_of(step())} / {bars} 小节 · 第 {beat_of(step())} 拍" }
        }
    }
}

fn course_view(mut lesson: Signal<Option<usize>>) -> Element {
    let lessons = [
        ("H 认识声音", "音高、长短、强弱，先听懂再写", "已完成"),
        ("He 写下第一句旋律", "用 5 个音写一句 4 拍的旋律", "已完成"),
        ("Li 节奏与拍子", "四分音符与八分音符的区别", "进行中"),
        ("C 让旋律重复", "重复是最便宜的作曲技巧", "未解锁"),
        ("N 加入和弦", "给旋律配 3 个和弦", "未解锁"),
        ("O 低音支撑", "贝斯如何托住整首歌", "未解锁"),
        ("Fe 编配四轨", "氦、碳、氧、氢一起响", "未解锁"),
        ("Ne 完成你的歌", "16 小节，导出并与乐队演出", "未解锁"),
    ];
    rsx! {
        div { class: "page-head",
            h2 { "学写歌" }
            p { "8 节课 · 已完成 2 节 · 每节 3-5 分钟" }
        }
        for (i, item) in lessons.iter().enumerate() {
            {
                let (t, s, st) = item;
                let idx_bg = if *st == "已完成" { "background:#e7efe5;color:#5e8c6a;" } else if *st == "进行中" { "background:#c15f3c;color:#fff;" } else { "background:#f2ede3;color:#a39b8e;" };
                let st_bg = if *st == "未解锁" { "background:#efeadf;color:#a39b8e;" } else if *st == "进行中" { "background:#c15f3c;color:#fff;" } else { "background:#f3e2d8;color:#c15f3c;" };
                rsx! {
                    div { class: "card lesson", onclick: move |_| lesson.set(Some(i)),
                        div { class: "idx", style: "{idx_bg}", "{i + 1}" }
                        div { class: "l-info",
                            div { class: "t", "{t}" }
                            div { class: "s", "{s}" }
                        }
                        div { class: "state", style: "{st_bg}", "{st}" }
                    }
                }
            }
        }
    }
}

fn band_view(
    tracks: Signal<Vec<TrackGrid>>,
    mut playing: Signal<bool>,
    mut step: Signal<usize>,
    bpm: Signal<u32>,
    len: Signal<usize>,
    mutes: Signal<Vec<bool>>,
) -> Element {
    let names = ["鼓手 氦氦", "贝斯 碳碳", "和弦 氧氧", "旋律 氢氢"];
    let bars = (len() / 16).max(1);
    let total = song_secs(len(), bpm());
    let t = tracks.read();
    let lanes: Vec<(String, String, Vec<bool>, bool)> = (0..4)
        .map(|i| {
            let tr = &t[i];
            let mut hits = Vec::new();
            for s in 0..len() {
                hits.push(tr.cells.iter().any(|r| r.get(s).copied().unwrap_or(false)));
            }
            (
                tr.track.name().to_string(),
                tr.track.color().to_string(),
                hits,
                mutes.read()[i],
            )
        })
        .collect();
    drop(t);
    let secs = step() as f64 * step_secs(bpm());
    rsx! {
        div { class: "page-head",
            h2 { "我的乐队" }
            p { "你写的歌，由它们来演奏" }
        }
        div { class: "band-stage",
            div { class: "lights" }
            div { class: "performers",
                for i in 0..4 {
                    div {
                        class: if mutes.read()[i] { "performer quiet" } else if playing() { "performer active" } else { "performer" },
                        img { src: band_img(i), alt: "" }
                        div { class: "nm", "{names[i]}" }
                    }
                }
            }
        }
        div { class: "card band-song",
            div { class: "mini",
                for (nm, color, hits, muted) in lanes.iter() {
                    div { class: "mini-row",
                        div { class: "mini-name", "{nm}" }
                        div { class: "mini-map",
                            for (i, h) in hits.iter().enumerate() {
                                div {
                                    class: if playing() && step() == i { "mini-cell now" } else { "mini-cell" },
                                    style: if *h && !*muted { format!("background:{};", color) } else { String::new() },
                                }
                            }
                        }
                    }
                }
            }
            div { class: "seek",
                input {
                    r#type: "range",
                    min: "0",
                    max: "{len() - 1}",
                    value: "{step()}",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<usize>() { step.set(v); }
                    },
                    onchange: move |e| {
                        if let Ok(v) = e.value().parse::<usize>() {
                            step.set(v);
                            if *playing.peek() {
                                let js = format!("window.__bnStart && window.__bnStart({v})");
                                spawn(async move { let _ = document::eval(&js).await; });
                            }
                        }
                    },
                }
            }
            div { class: "time-row",
                div { class: "tm", "{secs:.1}s" }
                div { class: "tm", "{total:.1}s" }
            }
            div { class: "transport",
                div {
                    class: "play-circle",
                    onclick: move |_| {
                        let p = playing();
                        playing.set(!p);
                        if p { step.set(0); }
                    },
                    if playing() { "❚❚" } else { "▶" }
                }
                div { class: "tinfo",
                    div { class: "tt", "我的作业 · H₂O" }
                    div { class: "ts", "{bars} 小节 · {len()} 格 · {bpm()} BPM · He / C / O / H" }
                }
                div { class: "dots", "⋯" }
            }
        }
    }
}

const CHORD_SETS: [(&str, &str, [usize; 8]); 4] = [
    ("卡农进行", "I – V – vi – iii – IV – I – IV – V", [4, 1, 5, 3, 2, 4, 2, 1]),
    ("50 年代进行", "I – V – vi – IV", [4, 1, 5, 2, 4, 1, 5, 2]),
    ("伤感进行", "vi – IV – I – V", [5, 2, 4, 1, 5, 2, 4, 1]),
    ("终止式练习", "ii – V – I – vi", [6, 1, 4, 5, 6, 1, 4, 5]),
];

fn studio_sheet(
    mut sheet: Signal<Option<StudioSheet>>,
    sel: Signal<usize>,
    mut tracks: Signal<Vec<TrackGrid>>,
    mut history: Signal<Vec<Vec<TrackGrid>>>,
    mut hpos: Signal<usize>,
    mut len: Signal<usize>,
    mut bpm: Signal<u32>,
    mut toast: Signal<Option<String>>,
    member: Signal<bool>,
    mut step: Signal<usize>,
) -> Element {
    let mut snap = move || {
        let s = tracks.read().clone();
        let l = {
            let mut h = history.write();
            let keep = hpos() + 1;
            h.truncate(keep);
            h.push(s);
            h.len()
        };
        hpos.set(l - 1);
    };
    let mut say = move |m: &str| {
        toast.set(Some(m.to_string()));
        spawn(async move {
            sleep_ms(1600).await;
            toast.set(None);
        });
    };
    let cur = sheet();
    rsx! {
        if let Some(kind) = cur {
            div {
                class: "mask",
                onclick: move |_| sheet.set(None),
                div {
                    class: "sheet",
                    onclick: move |e| { e.stop_propagation(); },
                    div { class: "grab" }
                    if kind == StudioSheet::Voice {
                        {
                            let cur_track = tracks.read()[sel()].track;
                            let cur_voice = tracks.read()[sel()].voice;
                            let cat = sel();
                            rsx! {
                                h3 { "音色库 · {cur_track.name()}" }
                                div { class: "sub", "每种音色由一只小动物演奏，共 24 种" }
                                div { class: "voice-grid",
                                    for (vi, (vname, animal, vcat)) in VOICES.iter().enumerate() {
                                        if *vcat as usize == cat {
                                            div {
                                                class: if cur_voice == vi { "voice-chip on" } else { "voice-chip" },
                                                onclick: move |_| {
                                                    tracks.write()[sel()].voice = vi;
                                                    let js = format!("window.__bnPreviewVoice && window.__bnPreviewVoice({})", vi);
                                                    spawn(async move { let _ = document::eval(&js).await; });
                                                    say(&format!("音色换成 {}", vname));
                                                },
                                                div { class: "vn", "{vname}" }
                                                div { class: "va", "{animal}" }
                                            }
                                        }
                                    }
                                }
                                div { class: "btn sheet-close", onclick: move |_| sheet.set(None), "完成" }
                            }
                        }
                    } else if kind == StudioSheet::Chords {
                        h3 { "和弦进行" }
                        div { class: "sub", "选一条写进和弦轨，之后还能改每一个格子" }
                        div { class: "chord-list",
                            for (name, degs, pat) in CHORD_SETS.iter() {
                                {
                                    let pat = *pat;
                                    let name2 = name.to_string();
                                    rsx! {
                                        div {
                                            class: "chord-row",
                                            onclick: move |_| {
                                                {
                                                    let mut t = tracks.write();
                                                    let c = &mut t[2];
                                                    for (s_i, d) in pat.iter().enumerate() {
                                                        for r in 0..c.cells.len() {
                                                            c.cells[r][s_i] = *d == r;
                                                        }
                                                    }
                                                }
                                                snap();
                                                sheet.set(None);
                                                say(&format!("已写入和弦轨 · {}", name2));
                                            },
                                            div { class: "ch-t", "{name}" }
                                            div { class: "ch-d", "{degs}" }
                                            div { class: "ch-b",
                                                for _ in pat.iter() {
                                                    div { class: "ch-block", style: "background:#c15f3c;" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        h3 { "创作设置" }
                        div { class: "sub", "1 小节 = 16 格；免费版最多 4 小节，会员可写到 10" }
                        div { class: "set-label", "长度" }
                        div { class: "set-row",
                            for b in [1usize, 2, 4, 10] {
                                {
                                    let n = b * 16;
                                    let on = len() == n;
                                    rsx! {
                                        div {
                                            class: if on { "set-chip on" } else { "set-chip" },
                                            onclick: move |_| {
                                                if n == 160 && !member() {
                                                    say("会员可用 · 免费版最多 4 小节");
                                                    return;
                                                }
                                                {
                                                    let mut t = tracks.write();
                                                    for tr in t.iter_mut() {
                                                        for r in tr.cells.iter_mut() {
                                                            r.resize(n, false);
                                                        }
                                                    }
                                                }
                                                let mut st = step();
                                                if st >= n { st = 0; }
                                                step.set(st);
                                                len.set(n);
                                                snap();
                                                say(&format!("已切换到 {b} 小节（{n} 格）"));
                                            },
                                            "{b}"
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "set-label", "速度（播放中改也立刻生效）" }
                        div { class: "set-row",
                            for v in [90u32, 100, 120, 140, 160] {
                                {
                                    let on = bpm() == v;
                                    rsx! {
                                        div {
                                            class: if on { "set-chip on" } else { "set-chip" },
                                            onclick: move |_| {
                                                bpm.set(v);
                                                say(&format!("{} BPM · 全曲 {}，这个设置不重开时钟也会立刻改每格长度", v, mmss(song_secs(len(), v))));
                                            },
                                            "{v}"
                                        }
                                    }
                                }
                            }
                        }
                        div {
                            class: "btn sheet-close",
                            onclick: move |_| {
                                let (msg, js) = export_midi(tracks.read().as_slice(), bpm(), len());
                                say(&msg);
                                if let Some(js) = js {
                                    spawn(async move { let _ = document::eval(&js).await; });
                                }
                                sheet.set(None);
                            },
                            "导出 MIDI · 4 轨 {len()} 格"
                        }
                    }
                }
            }
        }
    }
}

fn lesson_sheet(
    i: usize,
    mut lesson: Signal<Option<usize>>,
    mut screen: Signal<Screen>,
) -> Element {
    let items = [
        ("H 认识声音", "音高像台阶，长短像呼吸。先用耳朵分辨 8 个音的高低，再去写。"),
        ("He 写下第一句旋律", "只用 5 个音、4 拍，写一句你能哼出来的话。越简单越好。"),
        ("Li 节奏与拍子", "一拍里放一个音，还是两个音？节奏变了，情绪就变了。"),
        ("C 让旋律重复", "碳是骨架，重复也是。把第 1-4 小节原样放到第 5-8 小节。"),
        ("N 加入和弦", "Ⅰ-Ⅳ-Ⅴ 是最稳的进行。先给旋律找个家，再往里面加装饰。"),
        ("O 低音支撑", "贝斯只在每小节第一拍出现就够了，它负责稳住整首歌。"),
        ("Fe 编配四轨", "氦给律动，碳给根，氧给色彩，氢给性格。"),
        ("Ne 完成你的歌", "16 小节写完，导出，然后和乐队一起演一遍。"),
    ];
    let (t, body) = items[i];
    rsx! {
        div { class: "mask", onclick: move |_| lesson.set(None),
            div { class: "sheet", onclick: move |e| e.stop_propagation(),
                div { class: "grab" }
                h3 { "第 {i + 1} 节 · {t}" }
                div { class: "sub", "3-5 分钟 · 边做边学" }
                div { class: "body", "{body}" }
                button { class: "btn cta", onclick: move |_| { lesson.set(None); screen.set(Screen::Studio); }, "去创作台试试 →" }
            }
        }
    }
}

fn bottom_nav(mut screen: Signal<Screen>) -> Element {
    let cur = screen();
    rsx! {
        div { class: "bottom-nav",
            div { class: if cur == Screen::Home { "nav-item active" } else { "nav-item" }, onclick: move |_| screen.set(Screen::Home),
                span { class: "g", "⌂" } "练习室"
            }
            div { class: if cur == Screen::Library { "nav-item active" } else { "nav-item" }, onclick: move |_| screen.set(Screen::Library),
                span { class: "g", "▦" } "作品"
            }
            div { class: if cur == Screen::Studio { "nav-item active" } else { "nav-item" }, onclick: move |_| screen.set(Screen::Studio),
                span { class: "g", "♬" } "写曲子"
            }
            div { class: if cur == Screen::Course { "nav-item active" } else { "nav-item" }, onclick: move |_| screen.set(Screen::Course),
                span { class: "g", "✎" } "学写歌"
            }
            div { class: if cur == Screen::Band { "nav-item active" } else { "nav-item" }, onclick: move |_| screen.set(Screen::Band),
                span { class: "g", "▤" } "乐队"
            }
        }
    }
}
