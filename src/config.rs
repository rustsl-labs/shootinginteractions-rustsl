//! `config.toml`, with the keys of the original.
use sl_plugin::prelude::*;

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub is_enabled: bool,
    /// Logs what every shot hits.
    pub debug: bool,
    pub doors: Doors,
    pub checkpoints: Doors,
    pub gates: Doors,
    pub weapon_grid_lockers: Lockers,
    /// The pedestals of SCP items.
    pub bulletproof_lockers: BulletproofLockers,
    pub rifle_rack_lockers: Lockers,
    pub experimental_weapon_lockers: Lockers,
    pub scp127_container: Lockers,
    pub elevators: Elevators,
    pub frag_grenades: TimedProjectiles,
    pub flashbangs: TimedProjectiles,
    pub nuke_start_button: Simple,
    pub nuke_cancel_button: Simple,
    pub scp018: TimedProjectiles,
    pub scp2176: Simple,
    pub scp244: Simple,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            is_enabled: true,
            debug: false,
            doors: Doors::default(),
            checkpoints: Doors::default(),
            gates: Doors::default(),
            weapon_grid_lockers: Lockers::default(),
            bulletproof_lockers: BulletproofLockers::default(),
            rifle_rack_lockers: Lockers::default(),
            experimental_weapon_lockers: Lockers::default(),
            scp127_container: Lockers::default(),
            elevators: Elevators::default(),
            frag_grenades: TimedProjectiles::default(),
            flashbangs: TimedProjectiles::default(),
            nuke_start_button: Simple::default(),
            nuke_cancel_button: Simple::default(),
            scp018: TimedProjectiles::default(),
            scp2176: Simple::default(),
            scp244: Simple::default(),
        }
    }
}

/// What every interaction has. `minimum_penetration` is the armour penetration a weapon needs, in
/// percent.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Simple {
    pub is_enabled: bool,
    pub minimum_penetration: f32,
}
impl Default for Simple {
    fn default() -> Self {
        Self { is_enabled: true, minimum_penetration: 0. }
    }
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Doors {
    #[serde(flatten)]
    pub on: Simple,
    /// Whether the cards in the inventory count.
    pub remote_keycard: bool,
    #[serde(flatten)]
    pub lock: Lock,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Elevators {
    #[serde(flatten)]
    pub on: Simple,
    #[serde(flatten)]
    pub lock: Lock,
}

/// What a shot does to the button itself.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Lock {
    /// In percent.
    pub lock_chance: u8,
    /// In seconds. 0 or less lasts until somebody unlocks it.
    pub lock_duration: f32,
    pub move_before_locking: bool,
}
impl Default for Lock {
    fn default() -> Self {
        Self { lock_chance: 0, lock_duration: 10., move_before_locking: false }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Lockers {
    #[serde(flatten)]
    pub on: Simple,
    /// Whether the cards in the inventory count.
    pub remote_keycard: bool,
}
impl Default for Lockers {
    fn default() -> Self {
        Self { on: Simple::default(), remote_keycard: true }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct BulletproofLockers {
    #[serde(flatten)]
    pub locker: Lockers,
    /// Whether shots at the glass do nothing.
    pub only_keypad: bool,
}
impl Default for BulletproofLockers {
    fn default() -> Self {
        Self { locker: Lockers::default(), only_keypad: true }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct TimedProjectiles {
    #[serde(flatten)]
    pub on: Simple,
    /// In percent.
    pub custom_fuse_time_chance: u8,
    /// In seconds.
    pub custom_fuse_time_duration: f32,
    /// Whether the push of the bullet is `velocity_force`.
    pub additional_velocity: bool,
    pub velocity_force: f32,
    /// Whether the push also grows with the penetration of the weapon.
    pub scale_with_penetration: bool,
    pub velocity_penetration_multiplier: f32,
}
impl Default for TimedProjectiles {
    fn default() -> Self {
        Self {
            on: Simple::default(),
            custom_fuse_time_chance: 0,
            custom_fuse_time_duration: 0.,
            additional_velocity: false,
            velocity_force: 7.5,
            scale_with_penetration: false,
            velocity_penetration_multiplier: 7.5,
        }
    }
}
