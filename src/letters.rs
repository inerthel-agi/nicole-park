//! The map's letter for the partner (2026-12-16): Lucia's missions and Lucia herself are
//! shown on the map with an `L` (`blip_mission_lucia`, `blip_ambient_lucia`), Jason with a `J`. The game
//! has a letter of their own for many of the partners already (Mattia's `M` for Mandy, Vicki's `VW`, Kat's
//! `Ka`...): a picture is found in its dictionary by the hash of its name, and where the name asked for is
//! one of those, the partner's is looked for instead. Tried by hand first in the dictionary itself (the `L`
//! turned to an `M` on the map, 2026-12-16 23:2x). Nothing else is touched.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use crate::hook::{self, Patch, Regs};
use crate::{mem, settings, wears::say};

/// Which register holds the name asked for.
#[derive(Clone, Copy)]
enum Name {
    Rdx,
    R9,
}

/// The game's searches for a picture by its name's hash: in a dictionary (`rcx`) and its parents; in the
/// dictionaries' store by a slot and a name (two); and the map's own, by the dictionary's 64-bit hash
/// (`r8`) and the name (`r9`), which searches the dictionary itself (found 2026-12-16 23:53 by `watch` on
/// the `L`'s place in the markers' dictionary: the map read it there, and nowhere else).
const SEARCHES: [(usize, &[u8], Name, &str); 4] = [
    (0x0052_3d20, &[0x56, 0x0F, 0xB7, 0x41, 0x28], Name::Rdx, "picture by name"),
    (0x02ba_c9c0, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28], Name::Rdx, "picture by store and name"),
    (0x02ba_ce60, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x28], Name::Rdx, "picture by store and name, the other"),
    (0x01a2_fed0, &[0x41, 0x56, 0x56, 0x57, 0x55, 0x53], Name::R9, "picture by dictionary and name (the map's)"),
];

/// Each lead's two markers: a mission's, and the lead's own where they are.
const MARKERS: [[u32; 2]; settings::LEADS] = [[0xfe3d_c9b5, 0xd5c8_a0cc], [0x3fa6_ded3, 0x7fb9_3cf1]];

/// The letter of each partner that the game has (`blip_mission_<who>`; Mandy's is Mattia's `M`).
const LETTERS: [(&str, u32); 13] = [
    ("mandy", 0x5608_2e2d),
    ("vicki", 0x3314_5697),
    ("valentina", 0xefa7_0b10),
    ("andrea", 0x78b3_dd65),
    ("nicole", 0x9527_eb45),
    ("kat", 0x27b9_5ce8),
    ("roxy", 0x732a_f5a4),
    ("cal", 0xab2c_9799),
    ("raul", 0x8110_c5dc),
    ("boobie", 0x50a0_5d20),
    ("drequan", 0x0344_03b4),
    ("jason", 0x3fa6_ded3),
    ("lucia", 0xfe3d_c9b5),
];

/// The small letter in the corner of another icon, `blip_overlay_mission_l`, and the dictionary it is in (read
/// in the running game 2026-12-24). Of those the game has d, j, k, l, lg, r, rs and t, none for Nicole or Mandy:
/// the full letter of `LETTERS` is given in its place, in a frame wider than the picture, so that it is seen small
/// and in the corner. The map's search takes that frame as its fifth argument: four f32, the left, the top, the
/// width and the height in the picture's 64ths. (A picture of ours through VISE closed the game when a save was
/// loaded: 1.3.3, `tile.rs` of then.)
const SMALL_L: u32 = 0x8f02_7d27;
const MARKERS_DICTIONARY: u64 = 0x6d1c_c0f2_d547_99bb;
/// Where the game makes f32 of a frame's left and top (`vcvtsi2ss` of rcx and rax), read as never negative. The
/// same two of ecx and eax: with a sign, and no other for every frame the game has.
const FRAME_SITE: usize = 0x0018_5cf7;
const UNSIGNED: [u8; 10] = [0xc4, 0xe1, 0xfa, 0x2a, 0xc1, 0xc4, 0xe1, 0xf2, 0x2a, 0xc8];
const SIGNED: [u8; 10] = [0xc4, 0xe1, 0x7a, 0x2a, 0xc1, 0xc4, 0xe1, 0x72, 0x2a, 0xc8];

/// The frame handed to the game, which reads all of it at once.
#[repr(align(16))]
struct Frame([AtomicU32; 4]);
static FRAME: Frame = Frame([const { AtomicU32::new(0) }; 4]);
/// `SIGNED` is in place; and the small letter is given now.
static FRAMES: AtomicBool = AtomicBool::new(false);
static SMALL: AtomicBool = AtomicBool::new(false);

/// The frame that shows a picture at `percent` of its size, its middle at `x` and `y`.
fn frame_of([percent, x, y]: [i32; 3]) -> [i32; 4] {
    let side = 6400 / percent;
    [32 - x * 100 / percent, 32 - y * 100 / percent, side, side]
}

/// The letter put in place of each lead's markers now (0: none).
static NOW: [AtomicU32; settings::LEADS] = [AtomicU32::new(0), AtomicU32::new(0)];

fn letter_of(id: &str) -> u32 {
    LETTERS.iter().find(|l| l.0 == id).map_or(0, |l| l.1)
}

/// What is shown for each lead from now on: called every frame, cheap.
pub fn frame() {
    for lead in 0..settings::LEADS {
        let who = settings::character(lead);
        let on = !settings::restore() && settings::swap_places() && settings::map_letter() && who.key != 0;
        let letter = if on { letter_of(who.id) } else { 0 };
        if NOW[lead].swap(letter, Relaxed) != letter {
            let (name, whose) = (["Lucia", "Jason"][lead], if letter == 0 { "their own" } else { who.name });
            say(format_args!("letters: {name}'s markers show {whose}{} letter", if letter == 0 { "" } else { "'s" }));
        }
    }
    let small = settings::small_letter().filter(|_| FRAMES.load(Relaxed) && NOW[0].load(Relaxed) != 0);
    if let Some(small) = small {
        for (at, v) in FRAME.0.iter().zip(frame_of(small)) {
            at.store((v as f32).to_bits(), Relaxed);
        }
    }
    if SMALL.swap(small.is_some(), Relaxed) != small.is_some() {
        say(format_args!("letters: the small L in an icon's corner is {}", if small.is_some() { "the character's letter now" } else { "the game's" }));
    }
}

/// The name asked for, or the partner's letter in its place.
fn instead(name: u32) -> u32 {
    for (lead, markers) in MARKERS.iter().enumerate() {
        if markers.contains(&name) {
            let letter = NOW[lead].load(Relaxed);
            if letter != 0 {
                return letter;
            }
        }
    }
    name
}

fn change(register: &mut u64) {
    let name = *register as u32;
    let new = instead(name);
    if new != name {
        *register = (*register & !0xffff_ffff) | u64::from(new);
    }
}

unsafe extern "C" fn asked(regs: *mut Regs) {
    // SAFETY: the thunk hands the saved registers.
    change(unsafe { &mut (*regs).rdx });
}

unsafe extern "C" fn asked_r9(regs: *mut Regs) {
    // SAFETY: as above.
    let (dictionary, name) = unsafe { ((*regs).r8, (*regs).r9 as u32) };
    let letter = NOW[0].load(Relaxed);
    if name == SMALL_L && dictionary == MARKERS_DICTIONARY && letter != 0 && SMALL.load(Relaxed) {
        // SAFETY: as above; the fifth argument is on the caller's stack, past the return address and the four
        // places kept for the first ones. The frame is ours for good.
        unsafe {
            (*regs).r9 = u64::from(letter);
            std::ptr::addr_of_mut!((*regs).ret).add(5).write(FRAME.0.as_ptr() as u64);
        }
        return;
    }
    // SAFETY: as above.
    change(unsafe { &mut (*regs).r9 });
}

/// Apart from the mod's other hooks: when these cannot be placed, all else works.
pub fn install(base: usize) {
    let mut patches: Vec<Patch> = Vec::new();
    for (at, prologue, name, what) in SEARCHES {
        let before: hook::Before = match name {
            Name::Rdx => asked,
            Name::R9 => asked_r9,
        };
        match hook::hook_entry(base + at, prologue, before, what) {
            Ok(p) => patches.push(p),
            Err(e) => say(format_args!("letters: {e}")),
        }
    }
    let n = patches.len();
    match hook::write_live(&patches) {
        Ok(()) => say(format_args!("letters: {n} of {} hooks placed", SEARCHES.len())),
        Err(e) => say(format_args!("letters: NOT placed, the map keeps Lucia's L: {e}")),
    }
    let mut found = [0u8; UNSIGNED.len()];
    let signed = if mem::bytes(base + FRAME_SITE, &mut found) && found == UNSIGNED {
        hook::write_live(&[Patch { at: base + FRAME_SITE, expected: UNSIGNED.to_vec(), new: SIGNED.to_vec(), what: "a frame past a picture's edge" }])
    } else {
        Err(format!("bytes are {found:02x?}"))
    };
    match signed {
        Ok(()) => FRAMES.store(true, Relaxed),
        Err(e) => say(format_args!("letters: the small L in an icon's corner stays, frames are not as expected: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_markers_change() {
        let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        NOW[0].store(letter_of("mandy"), Relaxed);
        NOW[1].store(0, Relaxed);
        assert_eq!(instead(0xfe3d_c9b5), 0x5608_2e2d);
        assert_eq!(instead(0xd5c8_a0cc), 0x5608_2e2d);
        assert_eq!(instead(0x3fa6_ded3), 0x3fa6_ded3);
        assert_eq!(instead(0x1234_5678), 0x1234_5678);
        NOW[0].store(0, Relaxed);
        assert_eq!(instead(0xfe3d_c9b5), 0xfe3d_c9b5);
    }

    /// The small letter: as big as asked, its middle where it is asked for, and only the sign is new.
    #[test]
    fn the_small_letter() {
        assert_eq!(frame_of([100, 32, 32]), [0, 0, 64, 64]);
        for [percent, x, y] in [[70, 51, 17], [50, 60, 4], [20, 0, 64]] {
            let [left, top, width, height] = frame_of([percent, x, y]);
            // Where the middle of the picture is seen, in 64ths of the icon.
            let seen = |from: i32, side: i32| (32 - from) as f32 * 64.0 / side as f32;
            assert!((seen(left, width) - x as f32).abs() < 1.5 && (seen(top, height) - y as f32).abs() < 1.5, "{percent} {x} {y}");
        }
        let changed: Vec<(usize, u8)> = (0..UNSIGNED.len()).filter(|i| UNSIGNED[*i] != SIGNED[*i]).map(|i| (i, UNSIGNED[i] ^ SIGNED[i])).collect();
        assert_eq!(changed, [(2, 0x80), (7, 0x80)]);
        assert_eq!(FRAME.0.as_ptr() as usize % 16, 0);
    }

    /// What the map's search is handed: the saved registers, then the caller's stack from the return address on.
    #[test]
    fn the_small_letter_has_its_frame() {
        #[repr(C)]
        struct Called {
            regs: Regs,
            kept: [u64; 4],
            fifth: u64,
            sixth: u64,
        }
        let call = |r8: u64, r9: u64| {
            let mut c = Called { regs: Regs { r11: 0, r10: 0, r9, r8, rdx: 1, rcx: 2, rax: 3, flags: 0, ret: 4 }, kept: [5; 4], fifth: 6, sixth: 7 };
            // SAFETY: laid out as the thunk and the caller leave it.
            unsafe { asked_r9(std::ptr::addr_of_mut!(c).cast()) };
            assert!(c.regs.ret == 4 && c.kept == [5; 4] && c.sixth == 7 && (c.regs.rdx, c.regs.rcx, c.regs.r8) == (1, 2, r8));
            (c.regs.r9 as u32, c.fifth)
        };
        let _held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        let n = letter_of("nicole");
        NOW[0].store(n, Relaxed);
        SMALL.store(true, Relaxed);
        assert_eq!(call(MARKERS_DICTIONARY, u64::from(SMALL_L)), (n, FRAME.0.as_ptr() as u64));
        // The full letter keeps the frame it was asked with, and another dictionary's picture is another.
        assert_eq!(call(MARKERS_DICTIONARY, 0xfe3d_c9b5), (n, 6));
        assert_eq!(call(1, u64::from(SMALL_L)), (SMALL_L, 6));
        SMALL.store(false, Relaxed);
        assert_eq!(call(MARKERS_DICTIONARY, u64::from(SMALL_L)), (SMALL_L, 6));
        SMALL.store(true, Relaxed);
        NOW[0].store(0, Relaxed);
        assert_eq!(call(MARKERS_DICTIONARY, u64::from(SMALL_L)), (SMALL_L, 6));
        SMALL.store(false, Relaxed);
    }

    /// Held by each test that sets the letters (they run at once).
    static HELD: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// The names' hashes, as the game's (joaat, small letters).
    #[test]
    fn the_names() {
        fn joaat(s: &str) -> u32 {
            let mut h: u32 = 0;
            for c in s.to_lowercase().bytes() {
                h = h.wrapping_add(c as u32);
                h = h.wrapping_add(h << 10);
                h ^= h >> 6;
            }
            h = h.wrapping_add(h << 3);
            h ^= h >> 11;
            h.wrapping_add(h << 15)
        }
        assert_eq!(MARKERS, [[joaat("blip_mission_lucia"), joaat("blip_ambient_lucia")], [joaat("blip_mission_jason"), joaat("blip_ambient_jason")]]);
        assert_eq!(SMALL_L, joaat("blip_overlay_mission_l"));
        for (id, hash) in LETTERS {
            let name = if id == "mandy" { "blip_mission_mattia".to_string() } else { format!("blip_mission_{id}") };
            assert_eq!(joaat(&name), hash, "{id}");
        }
        for who in crate::roster::ALL.iter().chain(crate::roster::MEN) {
            assert!(LETTERS.iter().any(|l| l.0 == who.0) || ["petra", "baeluxe", "selina"].contains(&who.0), "{}", who.0);
        }
    }

    /// The three entries against the game's file: `GAME_EXE=... cargo test`.
    #[test]
    fn the_game_is_as_read() {
        let Ok(path) = std::env::var("GAME_EXE") else { return };
        let exe = std::fs::read(path).unwrap();
        for (at, prologue, _, what) in SEARCHES {
            // .text starts at rva 0x1000, file offset 0x400 in this build.
            let o = at - 0x1000 + 0x400;
            assert_eq!(&exe[o..o + prologue.len()], prologue, "{what}");
        }
        let o = FRAME_SITE - 0x1000 + 0x400;
        assert_eq!(exe[o..o + UNSIGNED.len()], UNSIGNED);
    }
}
