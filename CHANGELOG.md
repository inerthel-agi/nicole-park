# Changelog

## Nicole Park 1.5.1 (2026-12-26)

### Added

- `Play as Nicole` toggle in VISE's menu (`lucia = nicole` / `lucia = lucia`). Applies live in-game when `lucia_body = own`, or at the next save load when `lucia_body = theirs`.

### Fixed

- Reverting live from Nicole to Lucia restores Lucia's last worn outfit instead of her default look.

## Nicole Park 1.5.0 (2026-12-25)

### Changed

- The mod is one file, `nicole-park.asi`. It puts its page in VISE's menu itself. Delete `nicole-park.luau` from `scripts`.
- The switches on the page follow `protagonist-swap.ini` when it is changed while the game runs.

## Nicole Park 1.4.2 (2026-12-24)

### Fixed

- In Menyoo's online mode, a friend who plays as Lucia was drawn without details. The mod gave them a body of Nicole's, so Menyoo threw it away and made it again, about twice a second. A body another mod makes is now left as that mod asks for it.

## Nicole Park 1.4.1 (2026-12-24)

### Added

- Nicole Park takes Lucia's place, with her own model. She is the default in a new settings file (`lucia = nicole`).
- Nicole and Lucia change places in the story, in the game's texts and in the phone. Nicole's picture also shows in races and golf.
- Nicole's letter shows on the map in place of Lucia's L.
- `small_letter`: Nicole's letter in place of the small L in the corner of a map icon. Its size and place can be set. Off by default.
- Next Outfit and Previous Outfit in VISE's menu: Nicole's 15 own outfits. The choice is kept as `lucia_look`.
- Reset Hair and Reset Outfit give Nicole her own look back.

### Changed

- The files are `nicole-park.asi` and `nicole-park.luau`. The page of VISE's menu is Nicole Park.
- The names of the settings are the same as before. An older `protagonist-swap.ini` still works and keeps its choices.

### Fixed

- With `mod = off` after playing as Nicole, Lucia gets her own body back and nothing of Nicole's stays on her.
- The dirt that comes with some of Nicole's outfits is no longer added to Lucia's.
- Another `lucia_look` chosen while the game is open is put on once its files are loaded.
- After Reload plugins in VISE's menu, an outfit was changed 12 to 36 seconds later. It is changed at once again.
