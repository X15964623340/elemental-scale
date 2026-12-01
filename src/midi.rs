//! 把 16 分音符网格渲染成标准 MIDI 文件（format 1：一条指挥轨 + 四条乐器轨）。
//!
//! 时间基准固定在 `DIVISION = 480` 拍/四分音符，所以一格（16 分音符）正好 120 tick，
//! 与音频引擎 `60 / bpm / 4` 的秒数换算对齐；同一份谱子导出去，摊在别的 DAW 里还是同一首。

/// 一条乐器轨。格子按 `cells[row][step]` 排，`pitches` 是每一行对应的 MIDI 音高。
pub struct Lane {
    pub name: String,
    pub channel: u8,
    pub is_drum: bool,
    pub program: u8,
    pub pitches: [u8; 8],
    pub rows: usize,
    pub cells: Vec<Vec<bool>>,
}

const DIVISION: u32 = 480;

/// 一格（16 分音符）占多少 tick
pub fn step_ticks() -> u32 {
    DIVISION / 4
}

/// 渲染整首曲子，返回完整 `.mid` 字节。
pub fn render(bpm: u32, steps: usize, lanes: &[Lane]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4096);
    out.extend_from_slice(b"MThd");
    out.extend_from_slice(&6u32.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes()); // format 1
    out.extend_from_slice(&((lanes.len() + 1) as u16).to_be_bytes());
    out.extend_from_slice(&(DIVISION as u16).to_be_bytes());

    // ---- 指挥轨：轨名、速度、拍号
    let mut conductor = Vec::new();
    meta(&mut conductor, 0x03, "元素音阶".as_bytes());
    let us_per_quarter = 60_000_000u32 / bpm.max(30);
    conductor.extend(vlq(0));
    conductor.extend_from_slice(&[0xFF, 0x51, 0x03]);
    conductor.extend_from_slice(&[
        (us_per_quarter >> 16) as u8,
        (us_per_quarter >> 8) as u8,
        us_per_quarter as u8,
    ]);
    conductor.extend(vlq(0));
    conductor.extend_from_slice(&[0xFF, 0x58, 0x04, 4, 2, 24, 8]);
    conductor.extend(vlq(0));
    conductor.extend_from_slice(&[0xFF, 0x2F, 0x00]);
    chunk(&mut out, &conductor);

    let total_ticks = steps as u32 * step_ticks();

    for lane in lanes {
        // (tick, 同类事件的先后, 字节)：同一 tick 上先关旧音，再开新音
        let mut events: Vec<(u32, u8, Vec<u8>)> = Vec::new();
        events.push((0, 0, meta_bytes(0x03, lane.name.as_bytes())));
        events.push((0, 1, vec![0xC0 | (lane.channel & 0x0F), lane.program]));

        let drum = lane.is_drum;
        let duration = if drum {
            step_ticks() / 2
        } else {
            step_ticks()
        };
        for (row, line) in lane.cells.iter().enumerate().take(lane.rows) {
            let pitch = lane.pitches.get(row).copied().unwrap_or(60).min(127);
            for (step, on) in line.iter().enumerate().take(steps) {
                if !*on {
                    continue;
                }
                let tick = step as u32 * step_ticks();
                if tick >= total_ticks {
                    continue;
                }
                let vel = if drum { 112 } else { 100 };
                events.push((
                    tick,
                    3,
                    vec![0x90 | (lane.channel & 0x0F), pitch, vel],
                ));
                events.push((
                    (tick + duration).min(total_ticks),
                    2,
                    vec![0x80 | (lane.channel & 0x0F), pitch, 0x00],
                ));
            }
        }
        events.sort_by_key(|(tick, order, _)| (*tick, *order));

        let mut body = Vec::new();
        let mut last = 0u32;
        for (tick, _, bytes) in events {
            body.extend(vlq(tick - last));
            body.extend_from_slice(&bytes);
            last = tick;
        }
        body.extend(vlq(total_ticks - last));
        body.extend_from_slice(&[0xFF, 0x2F, 0x00]);
        chunk(&mut out, &body);
    }
    out
}

fn chunk(out: &mut Vec<u8>, body: &[u8]) {
    out.extend_from_slice(b"MTrk");
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(body);
}

fn meta(out: &mut Vec<u8>, kind: u8, data: &[u8]) {
    out.extend(vlq(0));
    out.extend_from_slice(&[0xFF, kind]);
    out.extend(vlq(data.len() as u32));
    out.extend_from_slice(data);
}

fn meta_bytes(kind: u8, data: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    meta(&mut v, kind, data);
    v
}

/// MIDI 的变长整数：低位在前，每字节最高位标记是否还有后续。
fn vlq(mut n: u32) -> Vec<u8> {
    let mut bytes = vec![(n & 0x7F) as u8];
    n >>= 7;
    while n > 0 {
        bytes.push(((n & 0x7F) as u8) | 0x80);
        n >>= 7;
    }
    bytes.reverse();
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lane(name: &str, channel: u8, program: u8, rows: usize) -> Lane {
        Lane {
            name: name.to_string(),
            channel,
            is_drum: false,
            program,
            pitches: [72, 71, 69, 67, 65, 64, 62, 60],
            rows,
            cells: vec![vec![false; 16]; rows],
        }
    }

    fn chunks(data: &[u8]) -> Vec<&[u8]> {
        let mut out = Vec::new();
        assert_eq!(&data[0..4], b"MThd");
        let header_len = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;
        let mut i = 8 + header_len;
        while i + 8 <= data.len() {
            assert_eq!(&data[i..i + 4], b"MTrk");
            let len = u32::from_be_bytes([data[i + 4], data[i + 5], data[i + 6], data[i + 7]]) as usize;
            out.push(&data[i + 8..i + 8 + len]);
            i += 8 + len;
        }
        out
    }

    #[test]
    fn header_is_format_one_with_five_tracks() {
        let lanes = vec![lane("鼓", 9, 0, 4), lane("贝斯", 0, 32, 8)];
        let bytes = render(120, 16, &lanes);
        assert_eq!(&bytes[0..4], b"MThd");
        assert_eq!(u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]), 6);
        assert_eq!(u16::from_be_bytes([bytes[8], bytes[9]]), 1);
        assert_eq!(u16::from_be_bytes([bytes[10], bytes[11]]), 3); // 1 + lanes
        assert_eq!(u16::from_be_bytes([bytes[12], bytes[13]]), 480);
    }

    #[test]
    fn tempo_track_carries_bpm() {
        let bytes = render(120, 16, &[]);
        // FF 51 03 07 A1 20 是 120 BPM 的 500000 微秒/四分音符
        let needle = [0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20];
        assert!(bytes.windows(needle.len()).any(|w| w == needle));

        let bytes = render(90, 16, &[]);
        let us = 60_000_000u32 / 90;
        let needle = [
            0xFF,
            0x51,
            0x03,
            (us >> 16) as u8,
            (us >> 8) as u8,
            us as u8,
        ];
        assert!(bytes.windows(needle.len()).any(|w| w == needle));
    }

    #[test]
    fn chunks_cover_the_whole_file() {
        let mut lanes = vec![lane("鼓", 9, 0, 4), lane("贝斯", 0, 32, 8)];
        lanes[0].cells[3][0] = true;
        lanes[0].cells[3][8] = true;
        lanes[1].cells[7][4] = true;
        let bytes = render(140, 16, &lanes);
        let parts = chunks(&bytes);
        assert_eq!(parts.len(), 3);
        let total: usize = parts.iter().map(|p| p.len() + 8).sum();
        assert_eq!(total + 14, bytes.len()); // 14 = MThd 8 字节 + 头信息 6 字节
    }

    #[test]
    fn note_events_match_the_grid() {
        let mut lanes = vec![lane("旋律", 2, 73, 8)];
        lanes[0].cells[0][0] = true;
        lanes[0].cells[3][4] = true;
        let bytes = render(120, 16, &lanes);
        let parts = chunks(&bytes);
        let melody = parts[1];
        let mut ons = 0;
        let mut i = 0;
        while i < melody.len() {
            let b = melody[i];
            if b == 0x90 || b == 0x92 {
                ons += 1;
            }
            i += 1;
        }
        assert_eq!(ons, 2);
    }

    #[test]
    fn note_lands_on_the_right_tick() {
        let mut lanes = vec![lane("旋律", 2, 73, 8)];
        lanes[0].cells[0][3] = true; // 第 4 格 = 3 × 120 tick
        let bytes = render(120, 16, &lanes);
        let melody = chunks(&bytes)[1];
        assert!(melody.windows(3).any(|w| w[0] == 0x92 && w[1] == 72 && w[2] == 100));
        // 变长整数 0x82 0x68 = 360 tick
        assert!(melody.windows(2).any(|w| w == [0x82, 0x68]));
    }

    #[test]
    fn empty_song_still_has_end_markers() {
        let lanes = vec![lane("空", 0, 0, 8)];
        let bytes = render(120, 16, &lanes);
        for part in chunks(&bytes) {
            assert!(part.windows(3).any(|w| w == [0xFF, 0x2F, 0x00]));
        }
    }
}
