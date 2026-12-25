//! The picture of Mandy's own hairstyle in the salon's and the mirror's menus (1.3.5), and the page of
//! memory by which a second copy of the mod finds the one that runs.
//!
//! The hairstyle that stands for hers (`mirror::OURS`) came with its own picture, another hair than the
//! one she gets. The game has one with her kind of hair: the mannequin of `MANNEQUIN`, a hairstyle
//! neither menu offers. A frame of these menus asks for its hairstyle's picture in one place
//! (game+0x22bfd73), by the hairstyle's name. There the mannequin's name is given in place of hers, and
//! all that follows is the game's own: what it loads, shows and lets go of is the mannequin's picture,
//! by its own name and its own key, however often the menus are opened.
//!
//! Only the picture's name changes: the hairstyle put on is the one the menu knows, at another place.
//!
//! 1.3.3 had a copy of that picture beside it, which VISE loaded through a script: without either of
//! the two the wrong one was seen (GitHub issue #8). Before that the key was changed where the game
//! finds a picture (`called::FIND_PICTURE`): it files what it loads under the key asked for and takes
//! it out under the key of what was found, so that was good for the first menu opened only.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::{Relaxed, Release}};

use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE, VirtualAlloc};

use crate::hook::{self, Regs};
use crate::{mem, mirror, wears::{self, say}};

/// A frame asks for its picture: the pictures there are, the frame's two names, the hairstyle's (r9),
/// its colour. The frame's names and the hairstyle's are noted together, to let go of it by later.
const ASK: usize = 0x27f_8910;
const ASK_SITE: usize = 0x22b_fd73;
/// The hairstyle of the game whose mannequin has long dark hair parted in the middle.
const MANNEQUIN: u32 = 0xc803_c0b1;

/// The page: "NICO", 2, and at +32 the routine VISE's frame is for, the running copy's (0: an older one). What is
/// between them was for the script of the mod's page in VISE's menu, until 1.4.2.
const PAGE: usize = 0x4d52_4c00_0000;
const MARK: u32 = u32::from_le_bytes(*b"NICO");
const FRAME: usize = 32;

static SAID: AtomicU32 = AtomicU32::new(0);

/// The hairstyle whose picture is to be asked for.
fn pictured(hairstyle: u32, mandy: impl FnOnce() -> bool) -> u32 {
    if hairstyle == mirror::OURS && mandy() { MANNEQUIN } else { hairstyle }
}

/// Before the one call of `ASK`.
unsafe extern "C" fn asked(regs: *mut Regs) {
    let regs = unsafe { &mut *regs };
    let hairstyle = regs.r9 as u32;
    let shown = pictured(hairstyle, wears::mandy_played);
    if shown != hairstyle {
        regs.r9 = u64::from(shown);
        if SAID.fetch_add(1, Relaxed) < 100 {
            say(format_args!("tile: her own hairstyle is shown with the game's picture of {shown:08x}"));
        }
    }
}

pub fn install(base: usize) {
    board();
    match hook::redirect_call(base + ASK_SITE, base + ASK, asked, false, "a hairstyle's picture").and_then(|p| hook::write_live(&[p])) {
        Ok(()) => say(format_args!("tile: 1 hook placed")),
        Err(e) => say(format_args!("tile: NOT placed: {e}")),
    }
}

fn board() {
    // SAFETY: a page of our own at a free address, or none.
    let page = unsafe { VirtualAlloc(PAGE as *const c_void, 0x1000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE) } as usize;
    if page != PAGE {
        say(format_args!("tile: no page at {PAGE:#x}: after Reload plugins in VISE's menu, outfits change later"));
        return;
    }
    // SAFETY: the page just made, readable and writable.
    unsafe {
        (*((PAGE + FRAME) as *const AtomicU64)).store(crate::vise_tick as *const () as u64, Relaxed);
        (*((PAGE + 4) as *const AtomicU32)).store(2, Relaxed);
        (*(PAGE as *const AtomicU32)).store(MARK, Release);
    }
}

/// The frame of the copy of the mod that runs in this game. `None`: it has not found the game yet, or is an older one.
pub fn running_frame() -> Option<crate::ViseFrame> {
    if mem::u32(PAGE)? != MARK {
        return None;
    }
    let at = mem::u64(PAGE + FRAME)? as usize;
    // SAFETY: that copy's own routine, as it wrote it; its hooks are in the game's code, so it stays for good.
    (at != 0).then(|| unsafe { std::mem::transmute::<usize, crate::ViseFrame>(at) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn only_hers_and_only_as_mandy() {
        assert_eq!(pictured(mirror::OURS, || true), MANNEQUIN);
        assert_eq!(pictured(mirror::OURS, || false), mirror::OURS);
        for other in [0, MANNEQUIN, 0xf37f_3a4b, 0x9121_fb18] {
            assert_eq!(pictured(other, || true), other);
        }
    }

    /// The copy that runs says where its frame is, and one that is off passes VISE's on to it, once.
    #[test]
    fn what_a_second_copy_reads() {
        board();
        assert_eq!([0, 4].map(|i| mem::u32(PAGE + i)), [Some(MARK), Some(2)]);
        assert_eq!(running_frame().map(|f| f as *const ()), Some(crate::vise_tick as *const ()));
        static SECONDS: Mutex<Vec<f64>> = Mutex::new(Vec::new());
        unsafe extern "C" fn running(_: *mut c_void, seconds: f64) {
            SECONDS.lock().unwrap().push(seconds);
        }
        // SAFETY: the page made above.
        let said = unsafe { &*((PAGE + FRAME) as *const AtomicU64) };
        crate::OFF.store(true, Relaxed);
        for frame in [running as *const () as u64, 0] {
            said.store(frame, Relaxed);
            // SAFETY: with `OFF` nothing but the frame said is run; with 0, an older copy's, nothing at all.
            unsafe { crate::vise_tick(std::ptr::null_mut(), 0.25) };
        }
        crate::OFF.store(false, Relaxed);
        assert!(running_frame().is_none());
        assert_eq!(*SECONDS.lock().unwrap(), [0.25]);
    }
}
