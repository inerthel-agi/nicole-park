//! The mod's own page, "Nicole Park", in VISE's menu (F4 or Insert, Extensions & Custom Menus), and what is pressed on
//! it. vise-menu has functions for the pages of other plugins (`vise_menu_get_ext_v1`, shown in VISE's
//! sdk/examples/custom_menu_plugin.cpp), so the mod is a single file. Until 1.4.2 a script put the page there,
//! `nicole-park.luau`: this one has the same id, so that vise-menu shows it in place of the script's.
//!
//! "Reload plugins" loads a new copy of vise-menu, without a page, and leaves the old one in the process: the page is put
//! in the newest copy each time.
//!
//! The menu calls on its own thread or on the game's. What is pressed is only noted there, and done on the mod's
//! (`settings::resets`).

use std::ffi::{c_char, c_void, CStr};
use std::sync::{Mutex, MutexGuard};

use windows_sys::Win32::System::LibraryLoader::{
    GetModuleHandleExW, GetProcAddress, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN,
};
use windows_sys::Win32::System::ProcessStatus::K32EnumProcessModules;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use crate::mem;

/// What a press asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    /// Another of the character's own looks (`lucia_look`): 1 the next, -1 the one before.
    Look(isize),
    ResetHair,
    ResetOutfit,
    /// A switch, and what it was turned to.
    Turn(Switch, bool),
}

/// The settings that have a switch on the page. The last two are only there while Lucia is Mandy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Switch {
    Nicole,
    Names,
    MapLetter,
    Fitness,
    AnimOwn,
}

struct Row {
    label: &'static CStr,
    about: &'static CStr,
    /// For a switch: which one. What it was turned to comes with the press.
    press: Press,
}

const ID: &CStr = c"nicole_park";
const TITLE: &CStr = c"Nicole Park";
const ABOUT: &CStr = c"Give Nicole her own look back, and choose what shows as hers.";
const COUNT: usize = 9;
/// The page, from top to bottom. vise-menu cuts a label at 80 characters and the text about it at 240.
static ROWS: [Row; COUNT] = [
    Row {
        label: c"Play as Nicole",
        about: c"On: Nicole takes Lucia's place (lucia = nicole). Off: revert to Lucia (lucia = lucia). Instant in-game with lucia_body = own; at the next load with lucia_body = theirs.",
        press: Press::Turn(Switch::Nicole, false),
    },
    Row {
        label: c"Next Outfit",
        about: c"The next of Nicole's own outfits: she has 15, and after the last comes the first. It is kept in the settings (lucia_look). Seen while lucia_clothes is off in the settings: when it is on she wears Lucia's clothes.",
        press: Press::Look(1),
    },
    Row {
        label: c"Previous Outfit",
        about: c"The one before, among Nicole's own outfits.",
        press: Press::Look(-1),
    },
    Row {
        label: c"Reset Hair",
        about: c"Nicole's own hair, brows and make-up again, in place of the salon's and the mirror's. A new visit to the salon or the mirror goes on her again.",
        press: Press::ResetHair,
    },
    Row {
        label: c"Reset Outfit",
        about: c"Nicole's own outfit again, in place of the clothes she wears now. New clothes from the wardrobe or a shop, and the story's, go on her again.",
        press: Press::ResetOutfit,
    },
    Row {
        label: c"Swap Names",
        about: c"On: Nicole and Lucia change names in the game's texts and prompts. Off: the game's own names; only the looks change. Needs swap_places = on in the settings.",
        press: Press::Turn(Switch::Names, false),
    },
    Row {
        label: c"Nicole's Letter on the Map",
        about: c"On: Nicole's letter in place of Lucia's L. Off: Lucia's L stays. Needs swap_places = on in the settings.",
        press: Press::Turn(Switch::MapLetter, false),
    },
    Row {
        label: c"Training Shows",
        about: c"On: the game's exercise shows on her body as it does on Lucia's: abs, muscle and a firmer shape as Lucia trains. Off: her body stays as it is.",
        press: Press::Turn(Switch::Fitness, false),
    },
    Row {
        label: c"Own Animations",
        about: c"On: she stands, walks, runs and sneaks with her own animations. Off: she moves as Lucia.",
        press: Press::Turn(Switch::AnimOwn, false),
    },
];

static PRESSED: Mutex<Vec<Press>> = Mutex::new(Vec::new());

fn noted() -> MutexGuard<'static, Vec<Press>> {
    PRESSED.lock().unwrap_or_else(|e| e.into_inner())
}

/// What was pressed since last asked here, in that order.
pub fn take() -> Vec<Press> {
    std::mem::take(&mut *noted())
}

/// vise-menu calls one of these two with the row's number.
unsafe extern "C" fn pressed(row: *mut c_void) {
    noted().push(ROWS[row as usize].press);
}

unsafe extern "C" fn turned(row: *mut c_void, on: i32) {
    if let Press::Turn(which, _) = ROWS[row as usize].press {
        noted().push(Press::Turn(which, on != 0));
    }
}

/// vise-menu's functions (vise_menu_ext_v1), up to the last one used here. Each answers 0 when it was done.
#[repr(C)]
struct Menu {
    size: u32,
    major: u16,
    minor: u16,
    register_submenu: unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *mut u64) -> i32,
    unregister_submenu: unsafe extern "C" fn(u64) -> i32,
    register_action: unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, unsafe extern "C" fn(*mut c_void), *mut c_void, *mut u64) -> i32,
    register_toggle: unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, i32, unsafe extern "C" fn(*mut c_void, i32), *mut c_void, *mut u64) -> i32,
    unregister_item: unsafe extern "C" fn(u64) -> i32,
    set_toggle_state: unsafe extern "C" fn(u64, i32) -> i32,
}

/// Where the page is.
#[derive(Default)]
pub struct Page {
    /// The newest copy of vise-menu a second ago (0: none), and the last one the page was made for.
    seen: usize,
    module: usize,
    /// The functions of that one. `None`: it has no page.
    menu: Option<&'static Menu>,
    /// Its numbers for the rows. 0: not there (yet).
    rows: [u64; COUNT],
}

impl Page {
    /// Once a second, on the mod's own thread. `mandy`: whether Lucia is Mandy; `on`: how a switch is set.
    pub fn step(&mut self, mandy: bool, on: impl Fn(Switch) -> bool) {
        let Some(newest) = newest() else { return };
        // Windows lists a module while it is still being loaded: one is used once it was there a second ago too.
        let ready = std::mem::replace(&mut self.seen, newest) == newest;
        if ready && newest != self.module {
            let menu = menu_of(newest).filter(|menu| {
                // SAFETY: as in `fill`.
                unsafe { (menu.register_submenu)(ID.as_ptr(), TITLE.as_ptr(), ABOUT.as_ptr(), &mut 0) == 0 }
            });
            crate::log(if menu.is_some() {
                "page: Nicole Park is in VISE's menu"
            } else {
                "page: NOT in VISE's menu, which takes no page here: protagonist-swap.ini has the same settings"
            });
            *self = Page { seen: newest, module: newest, menu, rows: [0; COUNT] };
        }
        if let Some(menu) = self.menu {
            self.fill(menu, mandy, on);
        }
    }

    /// Puts in the rows that are missing, and has the switches show the settings.
    fn fill(&mut self, menu: &Menu, mandy: bool, on: impl Fn(Switch) -> bool) {
        // While a press waits, the menu is ahead of the settings.
        let settled = noted().is_empty();
        for (i, (row, handle)) in ROWS.iter().zip(&mut self.rows).enumerate() {
            let (label, about, number) = (row.label.as_ptr(), row.about.as_ptr(), i as *mut c_void);
            // SAFETY: functions of a module that stays in the process (`menu_of`), called as VISE's header has them.
            // They copy the texts, and what they call later is in this module, which stays as its hooks do.
            unsafe {
                match (row.press, *handle) {
                    (Press::Turn(Switch::Fitness | Switch::AnimOwn, _), 0) if !mandy => {}
                    (Press::Turn(which, _), 0) => {
                        (menu.register_toggle)(ID.as_ptr(), label, about, on(which).into(), turned, number, handle);
                    }
                    (Press::Turn(which, _), there) if settled => {
                        (menu.set_toggle_state)(there, on(which).into());
                    }
                    (_, 0) => {
                        (menu.register_action)(ID.as_ptr(), label, about, pressed, number, handle);
                    }
                    _ => {}
                }
            }
        }
    }
}

/// Which copy of vise-menu a file is: 0 the one the game starts with, else the number of the reload that made it
/// (`vise-menu.<number>.<process>.asi`). `None`: another file.
fn copy_of(file: &str) -> Option<u64> {
    let file = file.to_ascii_lowercase();
    let between = file.strip_prefix("vise-menu")?.strip_suffix(".asi")?;
    if between.is_empty() {
        return Some(0);
    }
    let (number, process) = between.strip_prefix('.')?.split_once('.')?;
    process.parse::<u32>().ok()?;
    number.parse().ok()
}

/// The newest copy of vise-menu in this process, 0 without one. `None`: Windows did not say.
fn newest() -> Option<usize> {
    let mut modules = [std::ptr::null_mut(); 2048];
    let mut bytes = 0;
    // SAFETY: a list of ours, and its size.
    if unsafe { K32EnumProcessModules(GetCurrentProcess(), modules.as_mut_ptr(), std::mem::size_of_val(&modules) as u32, &mut bytes) } == 0 {
        return None;
    }
    let count = (bytes as usize / std::mem::size_of::<usize>()).min(modules.len());
    let copies = modules[..count].iter().filter_map(|m| Some((copy_of(&crate::module_path(*m).file_name()?.to_string_lossy())?, *m as usize)));
    Some(copies.max().map_or(0, |(_, module)| module))
}

/// The functions of a copy of vise-menu, which is kept in the process from then on. `None`: not as they are known here.
fn menu_of(module: usize) -> Option<&'static Menu> {
    // SAFETY: the module is only looked up by its address; then its own function is called, as VISE's header has it.
    let table = unsafe {
        let mut held = std::ptr::null_mut();
        if GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN, module as *const u16, &mut held) == 0 {
            return None;
        }
        let get = GetProcAddress(held, c"vise_menu_get_ext_v1".as_ptr().cast())?;
        std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn() -> usize>(get)()
    };
    let word = |i: usize| mem::u64(table.wrapping_add(8 * i));
    let head = word(0)?;
    let (size, major) = (head as u32 as usize, (head >> 32) as u16);
    let whole = major == 1 && size >= std::mem::size_of::<Menu>() && (1..std::mem::size_of::<Menu>() / 8).all(|i| word(i).is_some_and(|f| f != 0));
    // SAFETY: the table is that long, no function in it is missing, and its module stays.
    whole.then(|| unsafe { &*(table as *const Menu) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copies_of_vise_menu() {
        assert_eq!(["vise-menu.asi", "Vise-Menu.ASI", "vise-menu.9.25240.asi", "vise-menu.12.25240.asi"].map(copy_of), [Some(0), Some(0), Some(9), Some(12)]);
        for other in ["", "vise-mnk.asi", "vise-menu.dll", "vise-menu-extra.asi", "vise-menu.9.asi", "vise-menu.old.1.asi"] {
            assert_eq!(copy_of(other), None, "{other}");
        }
    }

    /// vise-menu cuts what is longer.
    #[test]
    fn the_texts_fit() {
        for (label, about) in ROWS.iter().map(|r| (r.label, r.about)).chain([(TITLE, ABOUT)]) {
            assert!((1..=80).contains(&label.count_bytes()) && (1..=240).contains(&about.count_bytes()), "{label:?}");
        }
    }

    /// A row as a vise-menu of our own got it: its label, a switch's state, and what a press of it does.
    struct Given {
        label: String,
        on: Option<bool>,
        press: Box<dyn Fn() + Send>,
    }
    static GIVEN: Mutex<Vec<Given>> = Mutex::new(Vec::new());

    fn give(label: *const c_char, on: Option<bool>, press: Box<dyn Fn() + Send>, handle: *mut u64) -> i32 {
        let mut given = GIVEN.lock().unwrap();
        // SAFETY: a text and a place of the caller's.
        unsafe {
            given.push(Given { label: CStr::from_ptr(label).to_str().unwrap().into(), on, press });
            *handle = given.len() as u64;
        }
        0
    }
    unsafe extern "C" fn submenu(_: *const c_char, _: *const c_char, _: *const c_char, _: *mut u64) -> i32 {
        0
    }
    unsafe extern "C" fn action(_: *const c_char, label: *const c_char, _: *const c_char, call: unsafe extern "C" fn(*mut c_void), user: *mut c_void, handle: *mut u64) -> i32 {
        let user = user as usize;
        give(label, None, Box::new(move || unsafe { call(user as *mut c_void) }), handle)
    }
    unsafe extern "C" fn toggle(_: *const c_char, label: *const c_char, _: *const c_char, on: i32, call: unsafe extern "C" fn(*mut c_void, i32), user: *mut c_void, handle: *mut u64) -> i32 {
        let user = user as usize;
        // Pressed, it is turned to what it is not at the start.
        give(label, Some(on != 0), Box::new(move || unsafe { call(user as *mut c_void, i32::from(on == 0)) }), handle)
    }
    unsafe extern "C" fn set(handle: u64, on: i32) -> i32 {
        GIVEN.lock().unwrap()[handle as usize - 1].on = Some(on != 0);
        0
    }
    unsafe extern "C" fn none(_: u64) -> i32 {
        1
    }

    /// The rows of Nicole's page, what each asks for, and the switches that follow the settings; Mandy has two more.
    #[test]
    fn what_is_on_the_page() {
        let menu = Menu { size: 0, major: 1, minor: 0, register_submenu: submenu, unregister_submenu: none, register_action: action, register_toggle: toggle, unregister_item: none, set_toggle_state: set };
        let shown = || GIVEN.lock().unwrap().iter().map(|g| (g.label.clone(), g.on)).collect::<Vec<_>>();
        let row = |label: &str, on| (label.to_string(), on);
        let mut page = Page::default();
        let names_only = |which| which == Switch::Names;
        for _ in 0..2 {
            // The second time everything is there already.
            page.fill(&menu, false, names_only);
            assert_eq!(
                shown(),
                [
                    row("Play as Nicole", Some(false)),
                    row("Next Outfit", None),
                    row("Previous Outfit", None),
                    row("Reset Hair", None),
                    row("Reset Outfit", None),
                    row("Swap Names", Some(true)),
                    row("Nicole's Letter on the Map", Some(false)),
                ]
            );
        }

        GIVEN.lock().unwrap().iter().for_each(|g| (g.press)());
        // A press waits: the switches are left as the menu has them, and follow the settings after it.
        page.fill(&menu, false, |_| true);
        assert_eq!(shown()[6].1, Some(false));
        assert_eq!(
            take(),
            [
                Press::Turn(Switch::Nicole, true),
                Press::Look(1),
                Press::Look(-1),
                Press::ResetHair,
                Press::ResetOutfit,
                Press::Turn(Switch::Names, false),
                Press::Turn(Switch::MapLetter, true),
            ]
        );
        assert!(take().is_empty());
        page.fill(&menu, false, |_| true);
        assert_eq!(shown()[6].1, Some(true));

        page.fill(&menu, true, |_| true);
        assert_eq!(shown()[7..], [row("Training Shows", Some(true)), row("Own Animations", Some(true))]);
    }

    /// The real vise-menu takes the page, and so does the copy of it that "Reload plugins" would make:
    /// `VISE_MENU=...\VODKA\plugins\vise-menu.asi cargo test`.
    #[test]
    fn the_real_vise_menu() {
        let Ok(path) = std::env::var("VISE_MENU") else { return };
        let load = |file: &std::path::Path| {
            let wide: Vec<u16> = file.to_str().unwrap().encode_utf16().chain([0]).collect();
            // SAFETY: a plugin the caller asked for.
            unsafe { windows_sys::Win32::System::LibraryLoader::LoadLibraryW(wide.as_ptr()) as usize }
        };
        let all = |page: &Page| page.rows[..7].iter().all(|h| *h != 0) && page.rows[7..] == [0, 0];
        let mut page = Page::default();
        page.step(false, |_| true);
        assert!(page.module == 0 && page.menu.is_none());

        let first = load(path.as_ref());
        page.step(false, |_| true);
        assert_eq!((page.seen, page.module), (first, 0));
        page.step(false, |_| true);
        assert!(first != 0 && page.module == first && all(&page));

        let copy = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("vise-menu.7.1.asi");
        std::fs::copy(&path, &copy).unwrap();
        let second = load(&copy);
        page.step(false, |_| true);
        assert_eq!((page.seen, page.module), (second, first));
        page.step(false, |_| true);
        assert!(![0, first].contains(&second) && page.module == second && all(&page));
        // Both have it, and a page nobody made is refused.
        for module in [first, second] {
            let menu = menu_of(module).unwrap();
            let put = |id: &CStr| unsafe { (menu.register_action)(id.as_ptr(), c"x".as_ptr(), c"".as_ptr(), pressed, std::ptr::null_mut(), &mut 0) };
            assert_eq!((put(ID), put(c"nobodys") != 0), (0, true));
        }
    }
}
