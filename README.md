<p align="center">
  <img src="assets/banner.svg" alt="ShootingInteractions: too far to press it? Shoot it." width="100%">
</p>

<p align="center">
  <a href="https://github.com/rustsl-labs/shootinginteractions-rustsl/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rustsl-labs/shootinginteractions-rustsl?style=flat-square&color=E8622C"></a>
  <a href="https://github.com/rustsl-labs/shootinginteractions-rustsl/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/rustsl-labs/shootinginteractions-rustsl/total?style=flat-square&color=2B2F36"></a>
  <a href="https://github.com/rustsl-labs/shootinginteractions-rustsl/actions/workflows/build.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/rustsl-labs/shootinginteractions-rustsl/build.yml?branch=main&style=flat-square&label=build"></a>
  <a href="https://github.com/rustsl-labs/rust-sl"><img alt="rust-sl 1.4.0 or newer" src="https://img.shields.io/badge/rust--sl-1.4.0%2B-2B2F36?style=flat-square"></a>
  <img alt="Made in Brazil" src="https://img.shields.io/badge/made%20in-Brazil%20%F0%9F%87%A7%F0%9F%87%B7-009C3B?style=flat-square&labelColor=FFDF00">
</p>

Shoot at a door button from across the room and the door opens. Shoot at a grenade on the floor and
it goes off.

| | Shoot at | What happens |
|:---:|---|---|
| 🚪 | Buttons of doors, gates and checkpoints | They open or close |
| 🛗 | Buttons of lifts | The lift goes to the next floor |
| 🔒 | Pedestals, weapon lockers, rifle racks, the SCP-127 container | They open or close, if you have the keycard |
| 💣 | Grenades, flashbangs and SCP-018 | They go off, and the kill is yours |
| 🏺 | SCP-244 and SCP-2176 | They break |
| ☢️ | Both warhead buttons | The countdown starts or stops |

A hit marker tells you that it worked.

This is a Rust port of
[ShootingInteractions](https://github.com/Unbistrackted/ShootingInteractions) 2.7.0 for
[rust-sl](https://github.com/rustsl-labs/rust-sl) servers.

## 📦 Installing

It needs rust-sl **1.4.0** or newer.

1. Download the file for your system from the
   [latest release](https://github.com/rustsl-labs/shootinginteractions-rustsl/releases/latest):

   | System | File |
   |---|---|
   | Windows | `shootinginteractions.dll` |
   | Linux | `libshootinginteractions.so` |

2. Put it in `RustSL/plugins/<port>`, or in `RustSL/plugins/global` to use it on every server of the
   computer.
3. Restart the server, or type `plugins reload` in its console.

<details>
<summary>Where is the <code>RustSL</code> folder?</summary>

| System | Folder |
|---|---|
| Windows | `%AppData%\SCP Secret Laboratory\RustSL` |
| Linux | `~/.config/SCP Secret Laboratory/RustSL` |

</details>

## ⚙️ Settings

The first start writes `RustSL/configs/<port>/ShootingInteractions/config.toml`. Change it and type
`plugins reload`.

At the top are `is_enabled`, which turns the whole plugin on or off, and `debug`, which logs what
every shot hits. Everything else has its own section:

```toml
[gates]
remote_keycard = true     # cards in the inventory open gates

[elevators]
lock_chance = 10          # one shot in ten breaks the button
lock_duration = 30.0      # for half a minute
```

| Sections | Settings |
|---|---|
| every section below | `is_enabled`, `minimum_penetration` |
| `doors`, `checkpoints`, `gates` | `remote_keycard`, `lock_chance`, `lock_duration`, `move_before_locking` |
| `elevators` | `lock_chance`, `lock_duration`, `move_before_locking` |
| `weapon_grid_lockers`, `rifle_rack_lockers`, `experimental_weapon_lockers`, `scp127_container` | `remote_keycard` |
| `bulletproof_lockers` (the pedestals of SCP items) | `remote_keycard`, `only_keypad` |
| `frag_grenades`, `flashbangs`, `scp018` | `custom_fuse_time_chance`, `custom_fuse_time_duration`, `additional_velocity`, `velocity_force`, `scale_with_penetration`, `velocity_penetration_multiplier` |
| `scp2176`, `scp244`, `nuke_start_button`, `nuke_cancel_button` | |

<details>
<summary>What every setting does</summary>

| Key | Default | What it does |
|---|:---:|---|
| `is_enabled` | `true` | Turns this interaction on or off |
| `minimum_penetration` | `0.0` | The armour penetration a weapon needs, in percent |
| `remote_keycard` | doors `false`, lockers `true` | Whether the cards in the inventory count. Without it, only bypass mode opens what asks for a card |
| `lock_chance` | `0` | How often a shot breaks the button, in percent. The door or lift is locked then |
| `lock_duration` | `10.0` | How long the lock lasts, in seconds. 0 or less lasts until somebody unlocks it |
| `move_before_locking` | `false` | Whether the door or lift still moves once before it is locked |
| `only_keypad` | `true` | Whether shots at the glass of a pedestal do nothing |
| `custom_fuse_time_chance` | `0` | How often a shot grenade gets the fuse below, in percent |
| `custom_fuse_time_duration` | `0.0` | That fuse, in seconds. 0 goes off at once |
| `additional_velocity` | `false` | Whether the bullet pushes the grenade with `velocity_force` |
| `velocity_force` | `7.5` | How hard |
| `scale_with_penetration` | `false` | Whether weapons with more penetration push harder |
| `velocity_penetration_multiplier` | `7.5` | How much harder |

</details>

## 🔀 Differences from the original

- **`minimum_penetration` works everywhere.** In the original, any value above 0 turns off grenades,
  SCP items and the warhead buttons, and weapons that pierce no armour at all never work.
- **Chambers without a permission need no card**, just like when you open them by hand.
- **The start button listens to `nuke_start_button`.** The original reads the settings of the cancel
  button for both.
- **SCP-018 really starts to bounce.** The original leaves it on the floor. One that is already
  bouncing is left alone.
- **A broken button only takes back its own lock.** If an admin or SCP-079 locked the lift too, it
  stays locked.
- **Doors that should move before they lock wait until they have really arrived**, checkpoints
  included.
- **Surface access passes aren't wasted.** Any other card that fits goes first.
- **Every door of a locker counts.** That includes the outer doors and the glass of the experimental
  weapon locker and the drawer of the big weapon locker.
- **Two shots at the same moment count once.** The door doesn't open and close again.
- **`accurate_bullets` and `custom_grenades` are gone.** They only do something in the EXILED version
  of the original.

## 🛠️ Building

You need stable Rust:

```sh
cargo build --release
```

The library is in `target/release`.

## 💛 Credits

The original [ShootingInteractions](https://github.com/Unbistrackted/ShootingInteractions) is by
**[IkaOverride](https://github.com/IkaOverride)** and maintained by
**[Unbistrackted](https://github.com/Unbistrackted)**. The Rust port is by
**[TryPr0x](https://trypr0x.lol)**.

Like the original, it is under the [GNU General Public License v3.0](LICENSE).
