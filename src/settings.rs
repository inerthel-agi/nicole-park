//! The mod's settings: `protagonist-swap.ini` beside the DLL, read again every second while the game
//! runs. For each of the two leads: which
//! character's look they wear, and which of that character's looks.

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::Relaxed};

use crate::page::{Press, Switch};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wardrobe {
    Off,
    On,
    Auto,
}

/// A character a lead can wear the look of: the name in the file, the name in the menu, and the
/// game's 64-bit key of the character's model (0: the lead as the game has them). The keys are
/// those of Menyoo DX12 3.1.0's names.json (MIT), whose keys for cs_vicki and the two leads are
/// the ones this mod had already.
pub struct Character {
    pub id: &'static str,
    pub name: &'static str,
    pub key: u64,
}

/// The leads: 0 Lucia, 1 Jason.
pub const LEADS: usize = 2;

/// The leads' own models (player_story000_00 and _01).
pub const LEAD_KEYS: [u64; LEADS] = [0x6b13_b6b4_3f95_9856, 0xfbf1_dae4_1545_b75d];
static ROSTERS: [OnceLock<Vec<Character>>; LEADS] = [OnceLock::new(), OnceLock::new()];

/// Those of `crate::roster::ALL` Lucia can be in this build, in its order.
const OFFERED: [&str; 2] = ["mandy", "nicole"];
/// Nicole's place in Lucia's list: who Lucia is until the file or the menu says otherwise.
const NICOLE_AT: usize = 2;

/// Each lead's list: themselves (index 0), then those of `crate::roster`.
pub fn roster(lead: usize) -> &'static [Character] {
    ROSTERS[lead].get_or_init(|| {
        let mut list = vec![Character { id: ["lucia", "jason"][lead], name: ["Lucia (herself)", "Jason (himself)"][lead], key: 0 }];
        // Mandy or Nicole for Lucia, Jason himself.
        let others = crate::roster::ALL.iter().filter(|c| lead == 0 && OFFERED.contains(&c.0));
        list.extend(others.map(|c| Character { id: c.0, name: c.1, key: c.2 }));
        list
    })
}

/// Where the one of `id` is in a lead's list. `None`: not offered, and nothing changes.
fn index_of(lead: usize, id: &str) -> Option<usize> {
    roster(lead).iter().position(|c| c.id == id)
}

/// Whether a lead is built from the character's own model (body, face and their animation), where
/// otherwise the lead keeps their own model and wears the character's look. On for Lucia since
/// 2026-12-14. Seen by the mod's author on 2026-12-07 with other characters, and not yet looked at
/// with Mandy: no voice once rebuilt, no melee, and a red health bar until a save and load made
/// while playing as the lead. `lucia_body = own` goes back to the other way.
static BODY: [AtomicBool; LEADS] = [AtomicBool::new(true), AtomicBool::new(true)];

/// Whether the lead is to be built from the character's own model.
pub fn body_theirs(lead: usize) -> bool {
    BODY[lead].load(Relaxed)
}

fn body_text(lead: usize) -> &'static str {
    if BODY[lead].load(Relaxed) { "theirs" } else { "own" }
}
/// Lucia starts as Nicole, Jason as himself.
static CHARACTER: [AtomicUsize; LEADS] = [AtomicUsize::new(NICOLE_AT), AtomicUsize::new(0)];
/// Who Lucia is to be from the next load on (the file and the menu): changed in the middle of a
/// session, the ped she is would be of a model the mod no longer takes for hers.
static WANTED: [AtomicUsize; LEADS] = [AtomicUsize::new(NICOLE_AT), AtomicUsize::new(0)];
/// The file has been read once: from then on only a load changes who Lucia is.
static READ: AtomicBool = AtomicBool::new(false);
/// The menu's last partner taken, its last "put her clothes on again" seen, and whether one waits.
static MENU_SEQ: AtomicU64 = AtomicU64::new(0);
static REDRESS_SEEN: AtomicU64 = AtomicU64::new(u64::MAX);
static REDRESS: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];

/// Whether the clothes were asked for again in the menu since last asked here for this lead.
pub fn take_redress(lead: usize) -> bool {
    REDRESS[lead].swap(false, Relaxed)
}

/// Asks for it: another look was taken (`wears::Lead::put_on`).
pub fn ask_redress(lead: usize) {
    REDRESS[lead].store(true, Relaxed);
}

/// 1.3.3 (test b): "Reset Hair" and "Reset Outfit" pressed in VISE's menu (`page`), each done once
/// by the game's next frame (`wears::Lead::reset`).
static RESET_HAIR: AtomicBool = AtomicBool::new(false);
static RESET_OUTFIT: AtomicBool = AtomicBool::new(false);

/// The resets pressed since last asked here: (hair, outfit).
pub fn take_reset() -> (bool, bool) {
    (RESET_HAIR.swap(false, Relaxed), RESET_OUTFIT.swap(false, Relaxed))
}
/// Whether one is waiting to be done.
pub fn reset_waits() -> bool {
    RESET_HAIR.load(Relaxed) || RESET_OUTFIT.load(Relaxed)
}

/// A session starts: the two are who the file and the menu say by now.
pub fn session_starts() {
    for lead in 0..LEADS {
        CHARACTER[lead].store(WANTED[lead].load(Relaxed), Relaxed);
    }
}

fn wanted(lead: usize) -> &'static Character {
    &roster(lead)[WANTED[lead].load(Relaxed).min(roster(lead).len() - 1)]
}

static LOOK: [AtomicUsize; LEADS] = [AtomicUsize::new(0), AtomicUsize::new(0)];
/// On unless the file says off: Lucia's 2 (the wardrobe's things go on, an outfit made for
/// Lucia herself does not), Jason's 1.
static WARDROBE: [AtomicU8; LEADS] = [AtomicU8::new(2), AtomicU8::new(1)];
static RESTORE: AtomicBool = AtomicBool::new(false);
/// "Swap places" (alpha 1.3): the character a lead plays as is shown as that lead wherever the
/// game has them, so that no scene shows the same character twice. On by default (the character's
/// own story scenes show Lucia in her place).
static PLACES: AtomicBool = AtomicBool::new(true);
/// "Lucia's clothes" (Mandy Love): an outfit of Lucia's own is put on the character's body, clothes
/// only, while the wardrobe is on (`wears::Lead::clothes_merged`). On unless the file says off.
static LUCIA_CLOTHES: AtomicBool = AtomicBool::new(true);

/// Lucia's hairstyles, hair colours and make-up (the salon's, the mirror's, the story's) on the
/// character too (`style`). Off: the character's own. On unless the file says off.
static LUCIA_HAIR: AtomicBool = AtomicBool::new(true);

/// While Lucia is built from the character's own model, the game takes that model for a lead's
/// (`known`): what it needs to let her speak. On unless the file says off.
static LUCIA_KNOWN: AtomicBool = AtomicBool::new(true);

pub fn lucia_known() -> bool {
    LUCIA_KNOWN.load(Relaxed)
}

/// More words of Lucia's record that can be lent to the character's, for trials: none unless the
/// file names them. `+0x128` is the set of face gestures, `+0x11c` default or defaultplayer,
/// `+0x110`, `+0x114` and `+0x118` hold the name `lucia`, `+0x10c` is not known.
pub const MORE: [usize; 6] = [0x10c, 0x110, 0x114, 0x118, 0x11c, 0x128];
static LUCIA_MORE: AtomicUsize = AtomicUsize::new(0);

pub fn lucia_more() -> impl Iterator<Item = usize> {
    let chosen = LUCIA_MORE.load(Relaxed);
    MORE.into_iter().enumerate().filter(move |(i, _)| chosen & (1 << i) != 0).map(|(_, off)| off)
}

fn more_of(text: &str) -> usize {
    text.split([' ', ',']).filter_map(|w| usize::from_str_radix(w.trim_start_matches("0x"), 16).ok()).filter_map(|off| MORE.iter().position(|m| *m == off)).fold(0, |all, i| all | 1 << i)
}

fn more_text() -> String {
    let all: Vec<String> = lucia_more().map(|off| format!("{off:x}")).collect();
    if all.is_empty() { "none".into() } else { all.join(" ") }
}

/// 1.3.5: with the two changed over (`swap_places`), whether the map shows the character's letter for
/// Lucia's, and whether the names change places. Asked for on the mod's page: some want only the looks.
static MAP_LETTER: AtomicBool = AtomicBool::new(true);
static NAMES: AtomicBool = AtomicBool::new(true);

/// The character's letter for the small L in the corner of a map icon (`letters`): how big, in percent of the
/// full letter, and where its middle is, in 64ths of the icon. A byte each; 0: the game's L stays, as it does
/// unless the file says otherwise.
static SMALL_LETTER: AtomicU32 = AtomicU32::new(0);
/// `small_letter = on`: about as big as the game's L and where that is, inside the icon (measured on two pictures of the map, 2026-12-24).
const SMALL_ON: [u8; 3] = [70, 51, 17];

pub fn small_letter() -> Option<[i32; 3]> {
    let [percent, x, y, _] = SMALL_LETTER.load(Relaxed).to_le_bytes();
    (percent != 0).then_some([percent, x, y].map(i32::from))
}

/// `off`, `on`, or the three numbers. `None`: none of these, and nothing changes.
fn small_of(text: &str) -> Option<u32> {
    let of = |[percent, x, y]: [u8; 3]| u32::from_le_bytes([percent, x, y, 0]);
    match text {
        "off" | "0" => Some(0),
        "on" | "1" => Some(of(SMALL_ON)),
        numbers => {
            let all: Option<Vec<u8>> = numbers.split_whitespace().map(|n| n.parse().ok()).collect();
            let three: [u8; 3] = all?.try_into().ok()?;
            ((20..=100).contains(&three[0]) && three[1] <= 64 && three[2] <= 64).then(|| of(three))
        }
    }
}

fn small_text(small: Option<[i32; 3]>) -> String {
    match small {
        None => "off".into(),
        Some(s) if s == SMALL_ON.map(i32::from) => "on".into(),
        Some([percent, x, y]) => format!("{percent} {x} {y}"),
    }
}

/// 1.3.5: on, Lucia's ankle monitor goes by the story; off, it is left out of every outfit.
static ANKLE_MONITOR: AtomicBool = AtomicBool::new(true);

pub fn ankle_monitor() -> bool {
    ANKLE_MONITOR.load(Relaxed)
}

/// On, the game's exercise shows on Mandy's body (`fitness`). Nothing for anyone else.
static FITNESS: AtomicBool = AtomicBool::new(true);

pub fn fitness() -> bool {
    FITNESS.load(Relaxed)
}

/// Mandy's own animations (`anim`): the switch of the page and, in the file only, each part of it. Nothing
/// for anyone else.
static ANIM_OWN: AtomicBool = AtomicBool::new(true);
static ANIM_WALK: AtomicBool = AtomicBool::new(true);
static ANIM_MOODS: AtomicBool = AtomicBool::new(true);
static ANIM_WATER: AtomicBool = AtomicBool::new(true);
static ANIM_EXTRA: AtomicBool = AtomicBool::new(true);
static ANIM_SPECIAL: AtomicBool = AtomicBool::new(true);
/// Which of the 14 walks: 0 the one the game draws for her, else 1 to 14.
static ANIM_WALK_STYLE: AtomicU8 = AtomicU8::new(0);

pub fn anim_own() -> bool {
    ANIM_OWN.load(Relaxed)
}
pub fn anim_walk() -> bool {
    ANIM_WALK.load(Relaxed)
}
pub fn anim_moods() -> bool {
    ANIM_MOODS.load(Relaxed)
}
pub fn anim_water() -> bool {
    ANIM_WATER.load(Relaxed)
}
pub fn anim_extra() -> bool {
    ANIM_EXTRA.load(Relaxed)
}
/// Always off and not a setting: an `anim_gestures` line in an older file is ignored.
pub fn anim_gestures() -> bool {
    false
}
pub fn anim_special() -> bool {
    ANIM_SPECIAL.load(Relaxed)
}
pub fn anim_walk_style() -> usize {
    ANIM_WALK_STYLE.load(Relaxed) as usize
}

fn style_text(style: usize) -> String {
    if style == 0 { "auto".into() } else { format!("{style:02}") }
}

/// `auto`, or 1 to 14 (`03` as well).
fn style_of(text: &str) -> Option<u8> {
    match text {
        "auto" | "0" => Some(0),
        n => n.parse::<u8>().ok().filter(|n| (1..=14).contains(n)),
    }
}

pub fn map_letter() -> bool {
    MAP_LETTER.load(Relaxed)
}
pub fn names() -> bool {
    NAMES.load(Relaxed)
}

pub fn lucia_hair() -> bool {
    LUCIA_HAIR.load(Relaxed)
}
pub fn lucia_clothes() -> bool {
    LUCIA_CLOTHES.load(Relaxed)
}
/// Whether Lucia has ever played as another character with this settings file. Only then does
/// the mod give her her own look back when she is herself again (`wears::Lead::worn`, "the way
/// back"). Before alpha 1.3.1 that ran for everyone, also with nothing chosen yet: a report of
/// 2026-12-06 (alpha 1.2 and 1.3, another build of the runtime, nobody chosen) crashed at every
/// load right after the mod had read an outfit of Lucia's own with only her head in it, which
/// that rule took for one made as another character.
static SWAPPED: [AtomicBool; LEADS] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Held while the file is read or written, so that a read never puts back what the menu has
/// just changed.
static FILE: Mutex<()> = Mutex::new(());

pub fn character_index(lead: usize) -> usize {
    CHARACTER[lead].load(Relaxed).min(roster(lead).len() - 1)
}

pub fn character(lead: usize) -> &'static Character {
    &roster(lead)[character_index(lead)]
}

pub fn look(lead: usize) -> usize {
    LOOK[lead].load(Relaxed)
}

/// Whether the game's own composed outfits (its wardrobe, barber, shops, a save's) go on a
/// lead who wears a character. AUTO is Lucia's only; for Jason it counts as ON.
pub fn wardrobe(lead: usize) -> Wardrobe {
    match WARDROBE[lead].load(Relaxed) {
        1 => Wardrobe::On,
        2 => Wardrobe::Auto,
        _ => Wardrobe::Off,
    }
}

/// The mod off: nobody is dressed in another look, and Lucia gets her own look back.
pub fn restore() -> bool {
    RESTORE.load(Relaxed)
}

/// Whether a lead has ever played as another character (see [`SWAPPED`]).
pub fn swapped(lead: usize) -> bool {
    SWAPPED[lead].load(Relaxed)
}

/// Whether the character a lead plays as is shown as that lead (the two swap places).
pub fn swap_places() -> bool {
    PLACES.load(Relaxed)
}

const HEAD: &str = "\
; The Protagonist Swap mod, Nicole Park. Read again every second while the game runs: edit, save, it applies.
; mod: on, or off (both leads as the game has them; before removing the mod, see Removing the mod in the README).
; lucia: nicole, or lucia (herself), applied at the next load. Below, the character is the one chosen here.
; lucia_look: the character's own outfit, from 0 (Nicole has 15; past the last one, the last). Next Outfit and Previous Outfit in VISE's menu change it. Seen while lucia_clothes or wardrobe is off.
; wardrobe: off (always the look above) or on (the game's wardrobe, barber and shops on the character).
; lucia_clothes: on, Lucia's own outfits (the save's, the story's) go on the character's body, clothes only (needs wardrobe = on); off, the character's own outfit in their place.
; lucia_hair: on, hairstyles, hair colours and make-up of the salon, the mirror and the story go on the character; off, her own hair and make-up come back at the next change of clothes or load.
; jason, jason_look, jason_wardrobe: Jason stays himself in this build.
; swap_places: on, the characters played and the two leads change places: in the story (no doubles in scenes), in their names and in the phone; off, as the game has them.
; map_letter: on, the character's letter on the map; off, Lucia's L stays (needs swap_places = on to matter).
; small_letter: on trial. on, the character's letter for the small L in the corner of a map icon; off, that L stays (needs map_letter = on). Or three numbers: its size in percent of the full letter (20 to 100), then where its middle is from the left and from the top (0 to 64). on is 70 51 17. Open the map again to see a change.
; names: on, the character and Lucia change names; off, the game's own names stay (needs swap_places = on to matter).
; lucia_body: theirs, Lucia is built from the character's own model (her face and its animation), applied at the next load; own, Lucia's model in the character's look. jason_model: the same for Jason.
; lucia_known: on, while she has the character's own model the game takes that model for Lucia's (her speech needs it); off, as before. Applied at the next load.
; lucia_more: none. Trials only: one more word of Lucia's record for the character's (128), applied at the next load.
; menu_seq: kept by the mod; leave it as it is.
; ankle_monitor: on, Lucia's ankle monitor shows while the story has her in it (the first chapter); off, never. Applied at the next change of clothes or load; turned on again, it comes back with the next outfit the story gives her.
; The settings below, anim_own to anim_special, change nothing with Nicole.
; anim_own: on, a character with animations of her own moves with them, through a copy of Lucia's movement group; off, she moves as Lucia. Each part, while anim_own is on:
; anim_walk: walking, running and standing (Normal), heels and stairs. anim_walk_style: auto (the walk the game draws for her) or 01 to 14.
; anim_moods: the moods casual, excited, brave and on_edge. anim_water: the nine of wading. anim_extra: stealth, cautious, injured and the end of a vault.
; fitness: on, her body shows the game's exercise as Lucia's does (relief and muscle); off, as before.
; anim_special: on, her walk (or her heels, or the indoor walk) in the 14 slots where Lucia has walks of her own: talking, relaxed, beside a partner, sexy, indoors. Needs anim_walk = on.
; lucia_was_swapped, jason_was_swapped: kept by the mod (yes once that lead has played as someone else: only then is their own look given back).
";

pub fn file() -> Option<PathBuf> {
    crate::SELF_PATH.get().map(|p| p.with_file_name("protagonist-swap.ini"))
}

fn text_now() -> String {
    let head: String = HEAD.lines().map(|l| format!("{l}\r\n")).collect();
    format!(
        "{head}mod = {}\r\nlucia = {}\r\nlucia_look = {}\r\nwardrobe = {}\r\nlucia_clothes = {}\r\nlucia_hair = {}\r\njason = {}\r\njason_look = {}\r\njason_wardrobe = {}\r\nswap_places = {}\r\nmap_letter = {}\r\nsmall_letter = {}\r\nnames = {}\r\nankle_monitor = {}\r\nlucia_was_swapped = {}\r\njason_was_swapped = {}\r\nlucia_body = {}\r\njason_model = {}\r\nlucia_known = {}\r\nlucia_more = {}\r\nmenu_seq = {}\r\nanim_own = {}\r\nanim_walk = {}\r\nanim_walk_style = {}\r\nanim_moods = {}\r\nanim_water = {}\r\nanim_extra = {}\r\nanim_special = {}\r\nfitness = {}\r\n",
        if restore() { "off" } else { "on" },
        wanted(0).id,
        look(0),
        if wardrobe(0) == Wardrobe::Off { "off" } else { "on" },
        if lucia_clothes() { "on" } else { "off" },
        if lucia_hair() { "on" } else { "off" },
        wanted(1).id,
        look(1),
        if wardrobe(1) == Wardrobe::Off { "off" } else { "on" },
        if swap_places() { "on" } else { "off" },
        if map_letter() { "on" } else { "off" },
        small_text(small_letter()),
        if names() { "on" } else { "off" },
        if ankle_monitor() { "on" } else { "off" },
        if swapped(0) { "yes" } else { "no" },
        if swapped(1) { "yes" } else { "no" },
        body_text(0),
        body_text(1),
        if lucia_known() { "on" } else { "off" },
        more_text(),
        MENU_SEQ.load(Relaxed),
        if anim_own() { "on" } else { "off" },
        if anim_walk() { "on" } else { "off" },
        style_text(anim_walk_style()),
        if anim_moods() { "on" } else { "off" },
        if anim_water() { "on" } else { "off" },
        if anim_extra() { "on" } else { "off" },
        if anim_special() { "on" } else { "off" },
        if fitness() { "on" } else { "off" },
    )
}

fn summary() -> String {
    format!(
        "settings: mod {}, Lucia as {} (from the next load: {}) look {}, wardrobe {:?}, Lucia's clothes {}, hair and make-up {}, known as Lucia {}, more words {}, Jason as {} (from the next load: {}) look {}, wardrobe {:?}, swap places {}, map letter {}, small letter {}, names {}, ankle monitor {}, own animations {} (walk {} style {}, moods {}, water {}, extra {}, special walks {}), her training shows {}",
        if restore() { "OFF" } else { "ON" },
        character(0).name,
        wanted(0).name,
        look(0),
        wardrobe(0),
        if lucia_clothes() { "ON" } else { "OFF" },
        if lucia_hair() { "ON" } else { "OFF" },
        if lucia_known() { "ON" } else { "OFF" },
        more_text(),
        character(1).name,
        wanted(1).name,
        look(1),
        wardrobe(1),
        if swap_places() { "ON" } else { "OFF" },
        if map_letter() { "ON" } else { "OFF" },
        small_text(small_letter()),
        if names() { "ON" } else { "OFF" },
        if ankle_monitor() { "ON" } else { "OFF" },
        if anim_own() { "ON" } else { "OFF" },
        if anim_walk() { "ON" } else { "OFF" },
        style_text(anim_walk_style()),
        if anim_moods() { "ON" } else { "OFF" },
        if anim_water() { "ON" } else { "OFF" },
        if anim_extra() { "ON" } else { "OFF" },
        if anim_special() { "ON" } else { "OFF" },
        if fitness() { "ON" } else { "OFF" }
    )
}

/// Reads the file (writing one if there is none). Returns a line for the log when something
/// changed.
pub fn reload() -> Option<String> {
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let path = file()?;
    if !path.exists() {
        let _ = std::fs::write(&path, text_now());
    }
    let text = std::fs::read_to_string(&path).ok()?;
    let before = summary();
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        let number = v.parse::<usize>().ok().filter(|n| *n < 64);
        match k.as_str() {
            "mod" => RESTORE.store(matches!(v.as_str(), "off" | "0"), Relaxed),
            "wardrobe" | "lucia_wardrobe" => WARDROBE[0].store(
                match v.as_str() {
                    // "on" is what "auto" was (and "auto" is still read): the menu has
                    // only OFF and ON for Lucia since 0.6.0.
                    "on" | "1" | "auto" => 2,
                    _ => 0,
                },
                Relaxed,
            ),
            "jason_wardrobe" => WARDROBE[1].store(if matches!(v.as_str(), "off" | "0") { 0 } else { 1 }, Relaxed),
            "swap_places" => PLACES.store(matches!(v.as_str(), "on" | "1"), Relaxed),
            "map_letter" => MAP_LETTER.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "small_letter" => {
                if let Some(small) = small_of(&v) {
                    SMALL_LETTER.store(small, Relaxed);
                }
            }
            "ankle_monitor" => ANKLE_MONITOR.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "names" => NAMES.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_clothes" => LUCIA_CLOTHES.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "menu_seq" => MENU_SEQ.store(v.parse().unwrap_or(0), Relaxed),
            "lucia_hair" => LUCIA_HAIR.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "lucia_known" => LUCIA_KNOWN.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_own" => ANIM_OWN.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_walk" => ANIM_WALK.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_moods" => ANIM_MOODS.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_water" => ANIM_WATER.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_extra" => ANIM_EXTRA.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_special" => ANIM_SPECIAL.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "fitness" => FITNESS.store(!matches!(v.as_str(), "off" | "0"), Relaxed),
            "anim_walk_style" => {
                if let Some(n) = style_of(&v) {
                    ANIM_WALK_STYLE.store(n, Relaxed);
                }
            }
            "lucia_more" => LUCIA_MORE.store(more_of(&v), Relaxed),
            "lucia_body" => BODY[0].store(v == "theirs", Relaxed),
            "jason_model" => BODY[1].store(v == "theirs", Relaxed),
            "lucia_was_swapped" => {
                // Never taken back by the file: once yes, yes.
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[0].store(true, Relaxed);
                }
            }
            "jason_was_swapped" => {
                if matches!(v.as_str(), "yes" | "on" | "1") {
                    SWAPPED[1].store(true, Relaxed);
                }
            }
            // `look` is alpha 4.0's name for Lucia's.
            "look" | "lucia_look" => {
                if let Some(n) = number {
                    LOOK[0].store(n, Relaxed);
                }
            }
            "jason_look" => {
                if let Some(n) = number {
                    LOOK[1].store(n, Relaxed);
                }
            }
            "lucia" => {
                if let Some(i) = index_of(0, &v) {
                    WANTED[0].store(i, Relaxed);
                }
            }
            "jason" => {
                if let Some(i) = index_of(1, &v) {
                    WANTED[1].store(i, Relaxed);
                }
            }
            _ => {}
        }
    }
    // What was chosen in the menu since: taken over the file's, and written in it.
    // (Not read, as while VISE puts it in place: the next second has it.)
    if let Some(chosen) = crate::menu::read() {
        let seen = REDRESS_SEEN.swap(chosen.redress, Relaxed);
        if seen != u64::MAX && chosen.redress != seen {
            REDRESS.iter().for_each(|r| r.store(true, Relaxed));
        }
        if chosen.seq != 0 && chosen.seq != MENU_SEQ.load(Relaxed) {
            MENU_SEQ.store(chosen.seq, Relaxed);
            if let Some(i) = chosen.partner.and_then(|who| index_of(0, who)) {
                WANTED[0].store(i, Relaxed);
            }
            if let Some(i) = chosen.jason.and_then(|who| index_of(1, who)) {
                WANTED[1].store(i, Relaxed);
            }
            save();
        }
    } else if !READ.load(Relaxed) {
        REDRESS_SEEN.store(0, Relaxed);
    }
    if !READ.swap(true, Relaxed) {
        session_starts();
        // 1.3.5: a file of an earlier version gets the settings that are new.
        if lacks_new(&text) || lacks_anim(&text) {
            save();
        }
    }
    // A file of an earlier version, or one written by hand, with a character for Lucia: she has
    // played as someone else. Kept in the file from here on.
    for lead in 0..LEADS {
        if character(lead).key != 0 && !SWAPPED[lead].swap(true, Relaxed) {
            save();
        }
    }
    let after = summary();
    (after != before).then_some(after)
}

/// Whether a settings file was written before the settings new in 1.3.5.
fn lacks_new(text: &str) -> bool {
    ["map_letter", "names", "ankle_monitor"].iter().any(|k| !text.lines().any(|l| l.split(';').next().and_then(|l| l.split_once('=')).is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(k))))
}

/// Whether a settings file lacks any of the newer settings in `ANIM_KEYS`.
fn lacks_anim(text: &str) -> bool {
    ANIM_KEYS.iter().any(|k| !text.lines().any(|l| l.split(';').next().and_then(|l| l.split_once('=')).is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(k))))
}
const ANIM_KEYS: [&str; 9] = ["small_letter", "anim_own", "anim_walk", "anim_walk_style", "anim_moods", "anim_water", "anim_extra", "anim_special", "fitness"];

/// Ten times a second, from the mod's own thread: what was pressed on the mod's page in VISE's menu since.
pub fn resets() {
    for press in crate::page::take() {
        let able = !restore() && character(0).key != 0;
        match press {
            Press::Turn(which, on) => turn(which, on),
            Press::Look(by) => turn_look(by),
            Press::ResetHair => reset(&RESET_HAIR, "Reset Hair", able),
            Press::ResetOutfit => reset(&RESET_OUTFIT, "Reset Outfit", able),
        }
    }
}

/// A reset pressed in VISE's menu. `able`: the mod is on and Lucia is another character; else nothing is done,
/// now or later.
fn reset(which: &AtomicBool, what: &str, able: bool) {
    crate::log(&format!("menu: {what} pressed in VISE's menu: {}", if able { "done in the game's next frame" } else { "nothing done, the mod is off or Lucia is herself" }));
    if able {
        which.store(true, Relaxed);
    }
}

/// "Next Outfit" (1) or "Previous Outfit" (-1) pressed in VISE's menu: another of the character's own looks,
/// kept in the file.
fn turn_look(by: isize) {
    let n = if restore() { 0 } else { crate::wears::looks() };
    if n == 0 {
        crate::log("menu: another outfit asked for in VISE's menu: nothing done, the mod is off, Lucia is herself or no save is loaded");
        return;
    }
    let to = look_after(look(0), n, by);
    change("lucia_look", &format!("to {to} (0 to {})", n - 1), || LOOK[0].store(to, Relaxed));
}

/// The look `by` places on from `now` among `n`: after the last comes the first.
fn look_after(now: usize, n: usize, by: isize) -> usize {
    (now.min(n - 1) as isize + by).rem_euclid(n as isize) as usize
}

/// The boolean setting of a switch on the mod's page, and its name in the file.
fn setting(which: Switch) -> Option<(&'static AtomicBool, &'static str)> {
    match which {
        Switch::Nicole => None,
        Switch::Names => Some((&NAMES, "names")),
        Switch::MapLetter => Some((&MAP_LETTER, "map_letter")),
        Switch::AnimOwn => Some((&ANIM_OWN, "anim_own")),
        Switch::Fitness => Some((&FITNESS, "fitness")),
    }
}

/// How the page is to show a switch (`page::Page::step`).
pub fn is_on(which: Switch) -> bool {
    match which {
        Switch::Nicole => !restore() && wanted(0).key != 0,
        other => setting(other).is_some_and(|(s, _)| s.load(Relaxed)),
    }
}

/// 1.3.5: a switch turned on the page in VISE's menu: from the next frame, and kept in the file.
/// Also while the mod is off: it is only a setting.
fn turn(which: Switch, on: bool) {
    if which == Switch::Nicole {
        let to = if on { NICOLE_AT } else { 0 };
        let who = roster(0)[to].id;
        change("lucia", who, || {
            WANTED[0].store(to, Relaxed);
            if !body_theirs(0) {
                CHARACTER[0].store(to, Relaxed);
                if on {
                    SWAPPED[0].store(true, Relaxed);
                    RESTORE.store(false, Relaxed);
                }
            } else if on && restore() {
                CHARACTER[0].store(0, Relaxed);
                RESTORE.store(false, Relaxed);
            }
        });
        return;
    }
    if let Some((setting, what)) = setting(which) {
        change(what, if on { "ON" } else { "OFF" }, || setting.store(on, Relaxed));
    }
}

/// A setting changed in VISE's menu: from the next frame, and kept in the file.
fn change(what: &str, state: &str, set: impl FnOnce()) {
    // First what was written in the file since the last second, so that it is not lost.
    if let Some(line) = reload() {
        crate::log(&line);
    }
    let _held = FILE.lock().unwrap_or_else(|e| e.into_inner());
    set();
    // Never over a file that cannot be read: what it says would be lost.
    let readable = file().is_some_and(|f| !f.exists() || std::fs::read_to_string(f).is_ok());
    // Another program may have it open for a moment.
    let saved = readable && (0..3).any(|i| {
        if i != 0 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        save()
    });
    if saved {
        crate::log(&format!("menu: {what} turned {state} in VISE's menu"));
    } else {
        crate::log(&format!("menu: {what} turned {state} in VISE's menu, but protagonist-swap.ini could not be written: it goes back to what the file says"));
    }
}

/// Writes the file with the current values (to a new file, then put in place, so that a read
/// never sees half of it). Called with [`FILE`] held. Whether it was written.
fn save() -> bool {
    let Some(path) = file() else { return false };
    let tmp = path.with_extension("ini.new");
    let done = std::fs::write(&tmp, text_now()).is_ok() && std::fs::rename(&tmp, &path).is_ok();
    if !done {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lucia can be herself, Mandy or Nicole, by the names older files have; Jason is himself.
    #[test]
    fn who_the_leads_can_be() {
        let ids = |lead| roster(lead).iter().map(|c| c.id).collect::<Vec<_>>();
        assert_eq!((ids(0), ids(1)), (vec!["lucia", "mandy", "nicole"], vec!["jason"]));
        assert_eq!(roster(0).iter().map(|c| c.key).collect::<Vec<_>>(), [0, crate::roster::MANDY, crate::roster::NICOLE]);
        assert_eq!(crate::roster::NICOLE, crate::people::ALL.iter().find(|p| p.id == "nicole").unwrap().key);
        assert_eq!([index_of(0, "nicole"), index_of(0, "mandy"), index_of(0, "lucia"), index_of(0, "vicki")], [Some(NICOLE_AT), Some(1), Some(0), None]);
        // A new file: Nicole, built from her own model, and the file says so.
        assert_eq!((character(0).id, wanted(0).id, character(1).id), ("nicole", "nicole", "jason"));
        assert!(text_now().contains("\r\nlucia = nicole\r\n") && text_now().contains("\r\nlucia_body = theirs\r\n"));
    }

    /// 1.3.5: only a file without the new settings is written again; a comment that names them is none.
    #[test]
    fn an_older_file_gets_the_new_settings() {
        assert!(lacks_new("; names: on\r\nmod = on\r\nswap_places = on\r\n"));
        assert!(lacks_new("map_letter = off\r\n"));
        assert!(!lacks_new("map_letter = off\r\n Names = on ; as it was\r\nankle_monitor = on\r\n"));
        assert!(!lacks_new(&text_now()));
    }

    /// The two buttons go round Nicole's 15 looks, from a number past the last one too.
    #[test]
    fn one_look_after_another() {
        assert_eq!([0, 7, 14, 40].map(|now| look_after(now, 15, 1)), [1, 8, 0, 0]);
        assert_eq!([0, 7, 14, 40].map(|now| look_after(now, 15, -1)), [14, 6, 13, 13]);
        assert_eq!((look_after(0, 1, 1), look_after(0, 1, -1)), (0, 0));
    }

    /// With the mod off or Lucia herself, a reset pressed is not done, then or later.
    #[test]
    fn no_reset_while_off_or_herself() {
        let asked = AtomicBool::new(false);
        reset(&asked, "Reset Hair", false);
        assert!(!asked.load(Relaxed));
        reset(&asked, "Reset Hair", true);
        assert!(asked.load(Relaxed));
    }

    /// The small letter: off unless asked for, and what is written is read back the same.
    #[test]
    fn the_small_letters_setting() {
        assert!(small_letter().is_none() && text_now().contains("\r\nsmall_letter = off\r\n"));
        let read = |text: &str| small_of(text).map(|s| s.to_le_bytes());
        assert_eq!((read("off"), read("on"), read("50 60 4")), (Some([0; 4]), Some([70, 51, 17, 0]), Some([50, 60, 4, 0])));
        for wrong in ["", "yes", "50", "50 60", "50 60 4 1", "10 54 17", "101 54 17", "76 65 17", "76 54 -1", "300 1 1"] {
            assert_eq!(small_of(wrong), None, "{wrong}");
        }
        for small in [None, Some([70, 51, 17]), Some([20, 0, 64])] {
            let [percent, x, y] = small.unwrap_or([0; 3]).map(|n| n as u8);
            assert_eq!(read(&small_text(small)), Some([percent, x, y, 0]));
        }
    }

    /// 1.4.0: a file without the animations' settings gets them; the walk is read and written back
    /// the same.
    #[test]
    fn the_animations_settings() {
        assert!(lacks_anim("mod = on\r\nmap_letter = off\r\nnames = on\r\nankle_monitor = on\r\n"));
        assert!(lacks_anim("; anim_own: on\r\nanim_own = on\r\n"));
        assert!(!lacks_anim(&text_now()));
        for key in ANIM_KEYS {
            assert!(HEAD.contains(&format!("; {key}")) || HEAD.contains(&format!(" {key}:")), "{key}");
        }
        assert_eq!(style_of("auto"), Some(0));
        assert_eq!(style_of("03"), Some(3));
        assert_eq!(style_of("14"), Some(14));
        assert_eq!(style_of("15"), None);
        assert_eq!(style_of("0x"), None);
        for n in 0..=14 {
            assert_eq!(style_of(&style_text(n)), Some(n as u8));
        }
        // The defaults: all on. No gestures (1.4.0).
        assert!(anim_own() && anim_walk() && anim_moods() && anim_water() && anim_extra() && anim_special() && !anim_gestures() && anim_walk_style() == 0);
        let text = text_now();
        for line in ["anim_own = on", "anim_walk = on", "anim_walk_style = auto", "anim_moods = on", "anim_water = on", "anim_extra = on", "anim_special = on"] {
            assert!(text.contains(line), "{line}");
        }
        assert!(!text.contains("anim_gestures"));
        // An older file with the gestures on: they stay off, and the file needs nothing new.
        let old = text.clone() + "anim_gestures = on\r\n";
        assert!(!lacks_anim(&old));
        assert!(!anim_gestures());
    }
}
