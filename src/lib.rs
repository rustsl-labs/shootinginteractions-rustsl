//! Shoot at buttons, lockers and grenades to use them.
//!
//! A port of [ShootingInteractions](https://github.com/Unbistrackted/ShootingInteractions) 2.7.0 by
//! IkaOverride, maintained by Unbistrackted.
use sl_plugin::prelude::*;

mod config;
#[cfg(test)]
mod tests;

use config::{Config, Lock, Lockers, Simple, TimedProjectiles};

/// How far away something can be, in metres.
const RANGE: f32 = 70.;
/// The reason of our locks, so that they go away without the ones of others.
const LOCK: DoorLock = DoorLock::ISOLATION;
/// How often to look whether a door or a lift has arrived, in seconds.
const LOOK_AGAIN: f32 = 0.1;
/// The shortest custom fuse. The original waits two frames.
const SHORTEST_FUSE: f32 = 0.05;
/// How fast a force of 1 makes a grenade: it pushes 0.5 kg for one step of Unity's physics.
const SPEED: f32 = 0.02 / 0.5;

pub struct ShootingInteractions {
    config: Config,
}

impl Plugin for ShootingInteractions {
    type Config = Config;

    fn enable(config: Config, hooks: &mut Hooks<Self>) -> Result<Self> {
        if config.is_enabled {
            hooks.on(Self::shot);
        } else {
            info!("is_enabled is false in the config, so this does nothing");
        }
        Ok(Self { config })
    }
}

/// A bullet on its way.
#[derive(Clone, Copy)]
struct Shot {
    by: Player,
    bypass: bool,
    direction: Vec3,
    /// From 0 to 1.
    penetration: f32,
}
impl Shot {
    fn may_use(&self, thing: Simple) -> bool {
        thing.is_enabled && self.penetration * 100. >= thing.minimum_penetration
    }
}

impl ShootingInteractions {
    fn shot(&mut self, e: &mut PlayerShot) {
        let shot = Shot {
            by: e.player,
            bypass: e.player.bypass_mode(),
            direction: e.player.look().direction(),
            penetration: e.item.penetration(),
        };
        let found = map::target(e.player.eye_position(), shot.direction, RANGE, Some(e.player));
        let Some((target, hit)) = found else { return };
        let done = self.hit(shot, target);
        if self.config.debug {
            let what = if done { "used" } else { "hit" };
            info!("{} {what} {target:?}, {:.1} m away", e.player.nickname(), hit.distance);
        }
        if done {
            e.player.hitmarker(1.);
        }
    }

    /// Whether something happened.
    fn hit(&self, shot: Shot, target: Target) -> bool {
        match target {
            Target::DoorButton(door) => self.door(shot, door),
            Target::Locker { locker, chamber, keypad } => self.locker(shot, locker, chamber, keypad),
            Target::ElevatorPanel(lift) => self.elevator(shot, lift),
            Target::Pickup(pickup) => self.pickup(shot, pickup),
            Target::WarheadStart => {
                let ready = warhead::is_unlocked()
                    && warhead::lever()
                    && !warhead::is_started()
                    && !warhead::is_detonated()
                    && warhead::cooldown() <= 0.;
                let done = ready && shot.may_use(self.config.nuke_start_button);
                if done {
                    warhead::start();
                }
                done
            }
            Target::WarheadStop => {
                let ready = warhead::is_started() && !warhead::is_locked();
                let done = ready && shot.may_use(self.config.nuke_cancel_button);
                if done {
                    warhead::stop();
                }
                done
            }
            _ => false,
        }
    }

    fn door(&self, shot: Shot, door: Door) -> bool {
        let settings = match door.kind() {
            DoorKind::Breakable => self.config.doors,
            DoorKind::Checkpoint => self.config.checkpoints,
            DoorKind::Gate => self.config.gates,
            _ => return false,
        };
        let locked = door.is_locked();
        if !shot.may_use(settings.on) || !still(door) || locked && !shot.bypass {
            return false;
        }
        let lock = !locked && chance(settings.lock.lock_chance);
        if lock && !settings.lock.move_before_locking {
            Lockable::Door(door).lock(settings.lock);
            if !shot.bypass {
                return false;
            }
        }
        let needs = door.permissions();
        if needs != DoorPermissions::NONE && !shot.bypass {
            let access = Access { needs, all: door.needs_all_permissions(), pass: !door.is_open() };
            if !settings.remote_keycard || !use_card(shot.by, access) {
                door.play_denied();
                return false;
            }
        }
        door.toggle();
        if lock && settings.lock.move_before_locking {
            Lockable::Door(door).lock_on_arrival(settings.lock);
        }
        true
    }

    fn locker(&self, shot: Shot, locker: Locker, chamber: u32, keypad: bool) -> bool {
        let settings: Lockers = match locker.kind() {
            LockerKind::Pedestal => {
                let pedestals = self.config.bulletproof_lockers;
                if pedestals.only_keypad && !keypad {
                    return false;
                }
                pedestals.locker
            }
            LockerKind::WeaponGrid => self.config.weapon_grid_lockers,
            LockerKind::RifleRack => self.config.rifle_rack_lockers,
            LockerKind::ExperimentalWeapon => self.config.experimental_weapon_lockers,
            LockerKind::Scp127 => self.config.scp127_container,
            _ => return false,
        };
        if !shot.may_use(settings.on) || !locker.can_interact(chamber) {
            return false;
        }
        let needs = locker.permissions(chamber);
        if needs != DoorPermissions::NONE && !shot.bypass {
            let access = Access { needs, all: true, pass: false };
            if !settings.remote_keycard || !use_card(shot.by, access) {
                locker.play_denied(chamber);
                return false;
            }
        }
        locker.set_open(chamber, !locker.is_open(chamber));
        true
    }

    fn elevator(&self, shot: Shot, lift: Elevator) -> bool {
        let settings = self.config.elevators;
        let locked = lift.locks() != DoorLock::NONE;
        let levels = lift.levels();
        if !shot.may_use(settings.on) || !lift.is_ready() || locked && !shot.bypass || levels < 2 {
            return false;
        }
        let lock = !locked && chance(settings.lock.lock_chance);
        if lock && !settings.lock.move_before_locking {
            Lockable::Elevator(lift).lock(settings.lock);
            if !shot.bypass {
                return false;
            }
        }
        lift.send((lift.level() + 1) % levels);
        if lock && settings.lock.move_before_locking {
            Lockable::Elevator(lift).lock_on_arrival(settings.lock);
        }
        true
    }

    fn pickup(&self, shot: Shot, pickup: Pickup) -> bool {
        let settings = match pickup.kind() {
            ItemType::GrenadeHE => self.config.frag_grenades,
            ItemType::GrenadeFlash => self.config.flashbangs,
            ItemType::SCP018 => self.config.scp018,
            kind => {
                let settings = match kind {
                    ItemType::SCP2176 => self.config.scp2176,
                    ItemType::SCP244a | ItemType::SCP244b => self.config.scp244,
                    _ => return false,
                };
                let done = shot.may_use(settings);
                if done {
                    pickup.shatter();
                }
                return done;
            }
        };
        // One that somebody threw is about to go off anyway.
        let done = shot.may_use(settings.on) && !pickup.is_live();
        if done {
            ignite(shot, pickup, settings);
        }
        done
    }
}

/// Turns a grenade on the floor into one that the shooter threw.
fn ignite(shot: Shot, pickup: Pickup, settings: TimedProjectiles) {
    let mut force = 1.;
    if settings.additional_velocity {
        force *= settings.velocity_force;
    }
    if settings.scale_with_penetration {
        force *= shot.penetration * settings.velocity_penetration_multiplier;
    }
    let custom = chance(settings.custom_fuse_time_chance);
    let fuse = custom.then(|| settings.custom_fuse_time_duration.max(SHORTEST_FUSE));
    let velocity = shot.direction * (force * SPEED);
    let (kind, position, rotation) = (pickup.kind(), pickup.position(), pickup.rotation());
    pickup.destroy();
    Pickup::throw(kind, position, velocity, Some(shot.by), fuse).set_rotation(rotation);
}

/// Whether a door is done with its last movement. Without looking how far open it is, two shots in
/// one frame would open and close it.
fn still(door: Door) -> bool {
    let target = if door.is_open() { 1. } else { 0. };
    (door.openness() - target).abs() < 0.05 && door.can_interact()
}

/// True in this many of 100 cases.
fn chance(percent: u8) -> bool {
    fastrand::u8(0..100) < percent
}

/// What a shot can break the button of.
#[derive(Clone, Copy)]
enum Lockable {
    Door(Door),
    Elevator(Elevator),
}
impl Lockable {
    fn lock(self, settings: Lock) {
        match self {
            Self::Door(door) => door.lock(LOCK),
            Self::Elevator(lift) => lift.lock(LOCK),
        }
        if settings.lock_duration > 0. {
            timer::after(settings.lock_duration, move |_: &mut ShootingInteractions| self.unlock()).this_round();
        }
    }
    fn unlock(self) {
        match self {
            Self::Door(door) => door.unlock(LOCK),
            Self::Elevator(lift) => lift.unlock(LOCK),
        }
    }
    /// Locks it once it stands still. Until then, others can still use it.
    fn lock_on_arrival(self, settings: Lock) {
        let look = move |_: &mut ShootingInteractions| {
            let (gone, arrived) = match self {
                Self::Door(door) => (!door.exists() || door.is_destroyed(), still(door)),
                Self::Elevator(lift) => (!lift.exists(), lift.is_ready()),
            };
            if arrived {
                self.lock(settings);
            } else if !gone {
                self.lock_on_arrival(settings);
            }
        };
        timer::after(LOOK_AGAIN, look).this_round();
    }
}

/// What something asks of a card.
#[derive(Clone, Copy)]
struct Access {
    needs: DoorPermissions,
    /// Whether a card needs all of `needs`, not just one.
    all: bool,
    /// Whether a surface access pass works too. The game only takes it to open doors.
    pass: bool,
}
impl Access {
    fn allows(self, card: DoorPermissions) -> bool {
        if self.all { card.has(self.needs) } else { card.0 & self.needs.0 != 0 }
    }
}

/// Whether the player has a card for this. A surface access pass is used up, so it comes last.
fn use_card(player: Player, access: Access) -> bool {
    let items = player.items();
    if items.iter().any(|i| access.allows(i.keycard_permissions())) {
        return true;
    }
    let usable = access.pass && access.allows(DoorPermissions::EXIT_GATES);
    let pass = items.iter().find(|i| usable && i.kind() == ItemType::SurfaceAccessPass);
    if let Some(pass) = pass {
        pass.remove();
    }
    pass.is_some()
}

sl_plugin::export_plugin!(ShootingInteractions, "ShootingInteractions");
