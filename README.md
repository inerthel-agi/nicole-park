# Nicole Park

![Nicole Park in aviator glasses — GTA VI story mode model swap](assets/nicole-park-banner.jpg)

Banner artwork based on GTA VI screenshots from [GTABase](https://www.gtabase.com/gta-6/characters/nicole-park) and [Leonidex](https://leonidex.com/wiki/characters/nicole-park).

A story-mode mod for GTA VI: Nicole Park takes Lucia's place, with her own model. It is a plugin (`.asi`) for VISE on Windows. It is made from the mods named under License.

Seen in the game with Nicole on 2026-12-24 and 2026-12-25, on one computer: her model, the names, her picture beside Jason's, her letter on the map, `small_letter = on`, the mod's page in VISE's menu and her 15 own outfits changed from that page. Not tried yet: the two switches on that page, an outfit change after Reload plugins, the fix for Menyoo's online mode (1.4.2), cutscenes, Lucia's clothes and hair on her, the two resets and the way back to Lucia.

## Requirements

- Your own copy of the game, Xbox version 1.0.2.1. On any other version the mod finds that the code differs and stays off.
- [VISE](https://github.com/letilav0/VISE), in any Windows runner it supports. Its README lists them. Tried with VISE 0.9.10, in VODKA and vodka-continued.
- To build: Rust, with the MSVC or the GNU toolchain. The GNU toolchain needs MinGW-w64 in the PATH.

## Install

Back up your saves and close the game. Remove any other swap mod first, with its script. Then copy the mod into the `plugins` folder beside the runner's `.exe`:

```powershell
Copy-Item mod\nicole-park.asi 'C:\path\to\runner\plugins\'
```

Up to 1.4.2 the mod came with a script. If `nicole-park.luau` is in the `scripts` folder beside `plugins`, delete it.

If there is a `protagonist-swap.ini` in `plugins` already, set `mod = on` and `lucia = nicole` in it.

To build the mod instead of using `mod/nicole-park.asi`:

```powershell
cargo build --release --locked
Copy-Item target\release\protagonist_swap.dll 'C:\path\to\runner\plugins\nicole-park.asi'
```

## Usage

Start the game and load a save. Lucia is Nicole from that load on.

VISE's menu (F4 or Insert, Extensions & Custom Menus) has the page Nicole Park:

| Item | Effect |
|---|---|
| Play as Nicole | The setting `lucia` (`nicole` or `lucia`). Switches live when `lucia_body` is `own`, or at the next load when `lucia_body` is `theirs`. |
| Next Outfit, Previous Outfit | Another of Nicole's 15 own outfits, kept as `lucia_look`. Seen while `lucia_clothes` or `wardrobe` is `off`. |
| Reset Hair | Nicole's own hair, brows and make-up again. |
| Reset Outfit | Nicole's own outfit again. |
| Swap Names | The setting `names`. |
| Nicole's Letter on the Map | The setting `map_letter`. |

### Removing the mod

Do not just delete the file. Your save has Nicole's body in it, and without the mod Lucia would be invisible. If that already happened, put the mod back and follow these steps.

1. Back up your saves.
2. Set `mod = off` in `protagonist-swap.ini`, with the game closed. If the file is not there, start the game once with the mod, close it, and look again.
3. Load your save and play as Lucia. Wait about a minute, then change her clothes at the wardrobe.
4. Open `protagonist-swap.log`, beside the mod, and find the last line with `removal:`. It must say the body is `Lucia's own`. If it does not, change her clothes again and look once more.
5. Save in a new slot, close the game and remove the mod.

Do not go by how she looks. With the mod there she looks right also when a save made then would not be clean.

## Configuration

The settings are in `protagonist-swap.ini`, beside the mod. The mod writes the file on the first run and reads it again every second.

| Name | Values | Default | Effect |
|---|---|---|---|
| `mod` | `on`, `off` | `on` | `off`: both leads as the game has them. |
| `lucia` | `nicole`, `lucia` | `nicole` | Who Lucia is, from the next load on. |
| `lucia_look` | number from 0 | `0` | Which of Nicole's 15 own outfits. Seen while `lucia_clothes` or `wardrobe` is `off`. |
| `wardrobe` | `on`, `off` | `on` | The game's wardrobe, barber and shops work on the character. |
| `lucia_clothes` | `on`, `off` | `on` | Lucia's outfits go on the character's body. Needs `wardrobe = on`. |
| `lucia_hair` | `on`, `off` | `on` | Hair and make-up of the salon, the mirror and the story go on the character. |
| `swap_places` | `on`, `off` | `on` | The character and Lucia change places in the story and in the phone. |
| `names` | `on`, `off` | `on` | Their names change too. Needs `swap_places = on`. |
| `map_letter` | `on`, `off` | `on` | The character's letter on the map. Needs `swap_places = on`. |
| `small_letter` | `off`, `on`, or `size x y` | `off` | The character's letter for the small L in the corner of a map icon. Needs `map_letter = on`. `on` is `70 51 17`: the size in percent (20 to 100), then the place of its middle (0 to 64). |
| `ankle_monitor` | `on`, `off` | `on` | `off`: never shown. |
| `lucia_body` | `theirs`, `own` | `theirs` | `own`: Lucia's model in the character's look, from the next load on. |
| `lucia_known` | `on`, `off` | `on` | The game takes the character's model for Lucia's. Her speech needs it. |
| `fitness`, `anim_own` and the other `anim_` settings | | | Nothing with Nicole. They come from the mod this one is made from. |

The file explains its other lines itself.

## Limitations

- Nicole moves as Lucia.
- The body Lucia trains in the game is not fitted to Nicole's. How it looks on her is not known.
- Skin can show through the waistband of trousers and shorts.
- The salon and the mirror have no "Default" of Nicole's. Reset Hair gives her own hair back.
- Spoken lines and their subtitles still say Lucia. The voice is Lucia's: the mod does not change any audio.
- The small letter in the corner of a map icon stays Lucia's L unless `small_letter` is set. The game has no small N: the mod shows the full one smaller. The small face on the mission card still shows Lucia.
- If something goes wrong with Nicole's model, set `lucia_body = own`.

## Disclaimer

- This is a free, unofficial fan project. It is not affiliated with, endorsed by or sponsored by Rockstar Games or Take-Two Interactive. Grand Theft Auto and its characters belong to their owners.
- The plugin contains no models, pictures or audio from the game. It has its own code, the numbers that identify pieces and places the game already has, and a few bytes used only to recognise the supported game version.
- It does not include, link to or help to obtain the game.
- It is for the story mode only. It does not touch online play.
- The scripts in `tools` generated parts of the source. You do not need to run them.
- It is provided as it is, without warranty. Use it at your own risk.

If you own any of the material and have a concern, please open an issue.

## License

GPL-3.0-or-later, see `LICENSE`. You may use, change and share it, with the source and these credits kept. The changes are in `CHANGELOG.md`.

- [Protagonist Swap Mod](https://github.com/Sweet-Victory/protagonist-swap-mod) by Sweet-Victory: the mod this is based on.
- [Mandy Love](https://github.com/Cosatal/Mandy-love) by Cosatal: made from it.
- [Mandy's ReLove](https://github.com/Chaneklaus/Mandys-ReLove) by Chaneklaus: made from that one. This mod is made from it.
- **KLVS and Z-ROX**: the item tables in `src/zrox.rs`, see `NOTICE-Z-ROX.md`.
- [Modmee Character Editor](https://github.com/Modmee/modmee-character-editor): the way clothes are put on another character.
- Darner (TrustNo1 and contributors): the hooks in `src/hook.rs`.
- Menyoo DX12 (joeplenty): the character keys.

Code also by tmntanno, Guanzhw and nickolasdeluca.
