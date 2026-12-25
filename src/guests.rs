//! Bodies another mod makes itself: a friend in Menyoo's online mode. Menyoo asks the game for a body of the
//! model the friend plays as, and compares the two every 15 frames. For a friend who plays as Lucia it was given
//! one of Nicole's model, as the game is for Lucia, so it threw it away and asked again, without end: 1675
//! bodies in 13 minutes, none there for long enough to get its clothes (seen 2026-12-24). So a body another mod
//! asks for is left as it is asked for, and so are the outfits it is given.

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use crate::hook::{self, Patch};
use crate::{mem, wears, wears::say};

/// `ped(parameters)`: makes a body. The game's own code calls it in one place, for its scripts.
pub(crate) const MAKE: usize = 0x03b6_a750;
pub(crate) const MAKE_PROLOGUE: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x30];
/// Where that one call returns to. Any other caller is another mod.
pub(crate) const BY_THE_GAME: usize = 0x04c0_cd74;
/// In the parameters: the model's number, and where the body is to stand.
const NUMBER: usize = 0x0c;
const STANDS: usize = 0x40;
/// A ped's model record, and its place: metres within a square of 32, then the square's two numbers.
const RECORD: usize = 0x20;
const PLACE: usize = 0x70;
const SQUARE: usize = 0x7c;

static BASE: AtomicUsize = AtomicUsize::new(0);
/// The routine itself, past the jump to `make`.
static ITSELF: AtomicUsize = AtomicUsize::new(0);
static SAID: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    /// Such a body is being made on this thread.
    static MAKING: Cell<bool> = const { Cell::new(false) };
}
/// The bodies so made: the ped and its model's record. The oldest go first.
static GUESTS: Mutex<Vec<(u64, u64)>> = Mutex::new(Vec::new());
const MOST: usize = 64;

/// Whether another mod's own body is being made on this thread.
pub(crate) fn making() -> bool {
    MAKING.get()
}

#[cfg(test)]
pub(crate) fn while_making<T>(f: impl FnOnce() -> T) -> T {
    MAKING.set(true);
    let done = f();
    MAKING.set(false);
    done
}

/// Whether the outfit asked for `ped` is to be left as it is. `built`: the ped is just being built, so whoever
/// was at this address before is gone. The player's own body never is such a one.
pub(crate) fn left_alone(ped: u64, built: bool) -> bool {
    if making() {
        return true;
    }
    let Ok(mut guests) = GUESTS.lock() else { return false };
    if built {
        guests.retain(|g| g.0 != ped);
    }
    guests.iter().any(|g| g.0 == ped && mem::u64(ped as usize + RECORD) == Some(g.1)) && ped != wears::player()
}

/// All peds are gone.
pub(crate) fn session_starts() {
    if let Ok(mut guests) = GUESTS.lock() {
        guests.clear();
    }
}

fn keep(ped: u64) {
    let (Some(record), Ok(mut guests)) = (mem::u64(ped as usize + RECORD), GUESTS.lock()) else { return };
    if guests.len() == MOST {
        guests.remove(0);
    }
    guests.push((ped, record));
}

/// Whether a body is asked for in the very place of the player's: their own next one. Menyoo's change of the
/// player's model makes it there, and Lucia is Nicole for the player.
fn in_place_of(player: usize, parameters: usize) -> bool {
    let metres = |at: usize| mem::u32(at).map(f32::from_bits);
    let Some(square) = mem::u32(player + SQUARE) else { return false };
    [square as i16, (square >> 16) as i16].into_iter().enumerate().all(|(i, square)| {
        let (here, there) = (metres(player + PLACE + 4 * i), metres(parameters + STANDS + 4 * i));
        here.zip(there).is_some_and(|(here, there)| (here + f32::from(square) * 32.0 - there).abs() < 0.01)
    })
}

/// In the place of the routine; `asker` is where its caller goes on.
unsafe extern "C" fn make(parameters: *mut c_void, asker: usize) -> u64 {
    let at = parameters as usize;
    let whose = mem::u32(at + NUMBER).filter(|_| asker != BASE.load(Relaxed) + BY_THE_GAME).and_then(wears::whose_model);
    let guest = whose.is_some() && !in_place_of(wears::player() as usize, at);
    // SAFETY: the routine's own first bytes and the rest of it, with the argument it was called with.
    let itself: unsafe extern "C" fn(*mut c_void) -> u64 = unsafe { std::mem::transmute(ITSELF.load(Relaxed)) };
    let before = MAKING.replace(guest);
    let ped = unsafe { itself(parameters) };
    MAKING.set(before);
    if let (Some(whose), true) = (whose, guest && ped != 0) {
        keep(ped);
        if SAID.fetch_add(1, Relaxed) < 200 {
            say(format_args!("guests: another mod made a body of {whose}'s model at {ped:#x} (a friend online?): left as it is"));
        }
    }
    ped
}

fn patch(entry: usize) -> Result<Patch, String> {
    let mut found = [0u8; MAKE_PROLOGUE.len()];
    if !mem::bytes(entry, &mut found) || found != MAKE_PROLOGUE {
        return Err(format!("bytes at {entry:#x} are {found:02x?}, expected {MAKE_PROLOGUE:02x?}"));
    }
    // jmp [rip]
    let jump = |to: usize| [&[0xFF, 0x25, 0, 0, 0, 0], &(to as u64).to_le_bytes()[..]].concat();
    ITSELF.store(hook::place(entry, &[&MAKE_PROLOGUE[..], &jump(entry + MAKE_PROLOGUE.len())].concat())?, Relaxed);
    // mov rdx, [rsp]: the asker, beside the one argument the routine takes.
    hook::replace_entry(entry, &MAKE_PROLOGUE, &[&[0x48, 0x8B, 0x14, 0x24], &jump(make as *const () as usize)[..]].concat(), "a body made")
}

/// Apart from the mod's other hooks: when this cannot be placed, the rest works as before.
pub fn install(base: usize) {
    BASE.store(base, Relaxed);
    match patch(base + MAKE).and_then(|p| hook::write_live(&[p])) {
        Ok(()) => say(format_args!("guests: hook placed: a friend's body in Menyoo's online mode is left as it is")),
        Err(e) => say(format_args!("guests: NOT placed, a friend who plays as Lucia is not drawn well: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_friends_outfits_are_left() {
        let mut friend = vec![0u64; 5];
        friend[RECORD / 8] = 0x1111;
        let ped = std::hint::black_box(&friend).as_ptr() as u64;
        assert!(!left_alone(ped, false));
        keep(ped);
        assert!(left_alone(ped, false));
        assert!(!left_alone(ped + 8, false));
        // Another ped at the same address: of another model, or just built.
        friend[RECORD / 8] = 0x2222;
        std::hint::black_box(&friend);
        assert!(!left_alone(ped, false));
        friend[RECORD / 8] = 0x1111;
        std::hint::black_box(&friend);
        assert!(!left_alone(ped, true));
        assert!(!left_alone(ped, false));
        // While one is being made, its first outfit too.
        assert!(while_making(|| left_alone(ped, true)));
        // No more than so many, and none after a load.
        let many: Vec<Vec<u64>> = (0..MOST + 1).map(|_| friend.clone()).collect();
        many.iter().for_each(|p| keep(p.as_ptr() as u64));
        assert!(!left_alone(many[0].as_ptr() as u64, false));
        assert!(left_alone(many[1].as_ptr() as u64, false) && left_alone(many[MOST].as_ptr() as u64, false));
        session_starts();
        assert!(!left_alone(many[1].as_ptr() as u64, false));
    }

    #[test]
    fn the_players_next_body_is_no_friends() {
        // -4950.8, 5339.0, as the game keeps it: squares -154 and 166.
        let mut player = [0u8; 0x80];
        player[PLACE..PLACE + 4].copy_from_slice(&(-22.8f32).to_le_bytes());
        player[PLACE + 4..PLACE + 8].copy_from_slice(&27.0f32.to_le_bytes());
        player[SQUARE..SQUARE + 2].copy_from_slice(&(-154i16).to_le_bytes());
        player[SQUARE + 2..SQUARE + 4].copy_from_slice(&166i16.to_le_bytes());
        let asked = |x: f32, y: f32| {
            let mut parameters = [0u8; 0x50];
            parameters[STANDS..STANDS + 4].copy_from_slice(&x.to_le_bytes());
            parameters[STANDS + 4..STANDS + 8].copy_from_slice(&y.to_le_bytes());
            in_place_of(std::hint::black_box(&player).as_ptr() as usize, std::hint::black_box(&parameters).as_ptr() as usize)
        };
        assert!(asked(-4950.8, 5339.0));
        assert!(!asked(-4950.8, 5339.5));
        assert!(!asked(-4942.8, 5339.0));
        assert!(!in_place_of(0, std::hint::black_box(&player).as_ptr() as usize));
    }

    /// The routine's first bytes with a short rest, called through the jump: it answers as before.
    #[test]
    fn a_body_is_still_made() {
        // mov rax, [rcx + 0x10]; add rsp, 0x30; pop rbx; pop rdi; pop rsi; ret
        let rest = [0x48, 0x8B, 0x41, 0x10, 0x48, 0x83, 0xC4, 0x30, 0x5B, 0x5F, 0x5E, 0xC3];
        let entry = hook::place(a_body_is_still_made as *const () as usize, &[&MAKE_PROLOGUE[..], &rest].concat()).unwrap();
        let new = patch(entry).unwrap().new;
        let ours = (entry as i64 + 5 + i64::from(i32::from_le_bytes(new[1..5].try_into().unwrap()))) as usize;
        // SAFETY: the bytes above, with the argument they take.
        let made: unsafe extern "C" fn(*const u64) -> u64 = unsafe { std::mem::transmute(ours) };
        assert_eq!(unsafe { made(std::hint::black_box(&[0u64, 0, 0x1234, 0]).as_ptr()) }, 0x1234);
        assert!(!making());
        // The asker is the address after the call: sub rsp, 0x28; mov rax, ...; call rax; add rsp, 0x28; ret
        let told = hook::place(entry, &[&[0x48, 0x8B, 0x14, 0x24, 0x48, 0x89, 0xD0, 0xC3][..]].concat()).unwrap();
        let caller = [&[0x48, 0x83, 0xEC, 0x28, 0x48, 0xB8], &(told as u64).to_le_bytes()[..], &[0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x28, 0xC3]].concat();
        let caller = hook::place(entry, &caller).unwrap();
        // SAFETY: as above.
        let ask: unsafe extern "C" fn() -> usize = unsafe { std::mem::transmute(caller) };
        assert_eq!(unsafe { ask() }, caller + 16);
    }
}
