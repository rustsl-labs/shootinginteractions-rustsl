//! Shots at a server that only knows what each test tells it.
use super::*;
use sl_plugin::abi::id;
use sl_plugin::host::{lend, Caller};
use std::collections::HashMap;

const PLAYER: Player = Player(5);
const GUN: Item = Item(9);
const DOOR: Door = Door(3);
const LOCKER: Locker = Locker(7);
const LIFT: Elevator = Elevator(2);
const THING: Pickup = Pickup(40);

#[derive(Default)]
struct Server {
    answers: HashMap<(u32, Vec<u8>), Vec<u8>>,
    changes: Vec<(u32, Vec<u8>)>,
}
impl Server {
    /// Somebody with a rifle looks at this.
    fn with(target: Target) -> Self {
        let mut server = Self::default();
        server.answer("Player.items()Vec<Item>", (PLAYER.0, ()), Vec::<Item>::new());
        server.answer("Item.penetration()f32", (GUN.0, ()), 0.6f32);
        server.answer("Player.look()Look", (PLAYER.0, ()), Look::default());
        let at = (Vec3::default(), Look::default().direction(), RANGE, Some(PLAYER));
        server.answer("map::target(Vec3,Vec3,f32,Option<Player>,)Option<(Target,RayHit)>", at, Some((target, RayHit::default())));
        server
    }
    fn answer(&mut self, call: &str, args: impl Serialize, value: impl Serialize) {
        let key = (id(call), postcard::to_stdvec(&args).unwrap());
        self.answers.insert(key, postcard::to_stdvec(&value).unwrap());
    }
    fn door(kind: DoorKind, needs: DoorPermissions) -> Self {
        let mut server = Self::with(Target::DoorButton(DOOR));
        server.answer("Door.exists()bool", (DOOR.0, ()), true);
        server.answer("Door.kind()DoorKind", (DOOR.0, ()), kind);
        server.answer("Door.permissions()DoorPermissions", (DOOR.0, ()), needs);
        server.answer("Door.can_interact()bool", (DOOR.0, ()), true);
        server
    }
    fn locker(kind: LockerKind, keypad: bool) -> Self {
        let mut server = Self::with(Target::Locker { locker: LOCKER, chamber: 1, keypad });
        server.answer("Locker.kind()LockerKind", (LOCKER.0, ()), kind);
        server.answer("Locker.permissions(u32,)DoorPermissions", (LOCKER.0, (1u32,)), DoorPermissions::ARMORY_1);
        server.answer("Locker.can_interact(u32,)bool", (LOCKER.0, (1u32,)), true);
        server
    }
    fn pickup(kind: ItemType) -> Self {
        let mut server = Self::with(Target::Pickup(THING));
        server.answer("Pickup.kind()ItemType", (THING.0, ()), kind);
        server
    }
    fn carrying(mut self, cards: &[(ItemType, DoorPermissions)]) -> Self {
        let items: Vec<Item> = (1..=cards.len() as u32).map(Item).collect();
        for (item, (kind, permissions)) in items.iter().zip(cards) {
            self.answer("Item.kind()ItemType", (item.0, ()), kind);
            self.answer("Item.keycard_permissions()DoorPermissions", (item.0, ()), permissions);
        }
        self.answer("Player.items()Vec<Item>", (PLAYER.0, ()), items);
        self
    }
    fn bypass(mut self) -> Self {
        self.answer("Player.bypass_mode()bool", (PLAYER.0, ()), true);
        self
    }
    /// Shoots, and tells whether the shooter saw a hit marker.
    fn shot(&mut self, config: Config) -> bool {
        self.changes.clear();
        let mut e = PlayerShot { player: PLAYER, item: GUN, kind: ItemType::GunE11SR };
        lend(self, || ShootingInteractions { config }.shot(&mut e));
        self.did("Player.hitmarker(f32,)")
    }
    fn did(&self, call: &str) -> bool {
        self.changes.iter().any(|c| c.0 == id(call))
    }
    fn arguments<T: serde::de::DeserializeOwned>(&self, call: &str) -> T {
        postcard::from_bytes(&self.changes.iter().find(|c| c.0 == id(call)).unwrap().1).unwrap()
    }
}
impl Caller for Server {
    fn call(&mut self, call: u32, args: &[u8], out: &mut Vec<u8>) -> bool {
        match sl_plugin::api::is_change(call) {
            Some(true) => self.changes.push((call, args.into())),
            Some(false) => match self.answers.get(&(call, args.into())) {
                Some(answer) => out.extend(answer),
                // Zeros, which are false, None, an empty list or the first name of an enum.
                None => out.extend([0; 32]),
            },
            None => panic!("the server has no such call"),
        }
        true
    }
}
fn config(f: impl FnOnce(&mut Config)) -> Config {
    let mut config = Config::default();
    f(&mut config);
    config
}

const O5: (ItemType, DoorPermissions) = (ItemType::KeycardO5, DoorPermissions::ALL);
const PASS: (ItemType, DoorPermissions) = (ItemType::SurfaceAccessPass, DoorPermissions::NONE);

#[test]
fn doors_open_and_close() {
    let mut door = Server::door(DoorKind::Breakable, DoorPermissions::NONE);
    assert!(door.shot(Config::default()));
    assert_eq!(door.arguments::<(u32, (bool,))>("Door.set_open(bool,)"), (DOOR.0, (true,)));
    door.answer("Door.is_open()bool", (DOOR.0, ()), true);
    assert!(!door.shot(Config::default()) && door.changes.is_empty(), "it still opens");
    door.answer("Door.openness()f32", (DOOR.0, ()), 0.999f32);
    assert!(door.shot(Config::default()));
    assert_eq!(door.arguments::<(u32, (bool,))>("Door.set_open(bool,)"), (DOOR.0, (false,)));

    assert!(!door.shot(config(|c| c.doors.on.is_enabled = false)));
    assert!(door.shot(config(|c| c.gates.on.is_enabled = false)));
    door.answer("Door.can_interact()bool", (DOOR.0, ()), false);
    assert!(!door.shot(Config::default()) && door.changes.is_empty());
}

#[test]
fn weapons_need_enough_penetration() {
    let mut door = Server::door(DoorKind::Breakable, DoorPermissions::NONE);
    assert!(door.shot(config(|c| c.doors.on.minimum_penetration = 60.)));
    assert!(!door.shot(config(|c| c.doors.on.minimum_penetration = 61.)));
    // Even weapons without any work by default.
    door.answer("Item.penetration()f32", (GUN.0, ()), 0f32);
    assert!(door.shot(Config::default()));
}

#[test]
fn card_doors_refuse_unless_cards_in_the_inventory_count() {
    let remote = || config(|c| c.gates.remote_keycard = true);
    let mut gate = Server::door(DoorKind::Gate, DoorPermissions::EXIT_GATES).carrying(&[O5]);
    assert!(!gate.shot(Config::default()));
    assert!(gate.did("Door.play_denied()") && !gate.did("Door.set_open(bool,)"));
    assert!(gate.shot(remote()));
    assert!(gate.did("Door.set_open(bool,)") && !gate.did("Item.remove()"));

    let mut gate = Server::door(DoorKind::Gate, DoorPermissions::EXIT_GATES).carrying(&[]);
    assert!(!gate.shot(remote()));
    assert!(gate.bypass().shot(Config::default()));

    // A pass goes after every other card, and only opens.
    let mut gate = Server::door(DoorKind::Gate, DoorPermissions::EXIT_GATES).carrying(&[PASS, O5]);
    assert!(gate.shot(remote()) && !gate.did("Item.remove()"));
    let mut gate = Server::door(DoorKind::Gate, DoorPermissions::EXIT_GATES).carrying(&[PASS]);
    assert!(gate.shot(remote()) && gate.did("Item.remove()"));
    gate.answer("Door.is_open()bool", (DOOR.0, ()), true);
    assert!(!gate.shot(remote()) && !gate.did("Item.remove()"));
}

#[test]
fn locks_keep_doors_shut_and_shots_can_lock_them() {
    let mut door = Server::door(DoorKind::Checkpoint, DoorPermissions::NONE);
    door.answer("Door.locks()DoorLock", (DOOR.0, ()), DoorLock::WARHEAD);
    assert!(!door.shot(Config::default()));
    assert!(door.bypass().shot(Config::default()));

    let breaking = || config(|c| c.checkpoints.lock.lock_chance = 100);
    let mut door = Server::door(DoorKind::Checkpoint, DoorPermissions::NONE);
    assert!(!door.shot(breaking()));
    assert!(door.did("Door.lock(DoorLock,)") && !door.did("Door.set_open(bool,)"));
    let mut door = door.bypass();
    assert!(door.shot(breaking()));
    assert!(door.did("Door.lock(DoorLock,)") && door.did("Door.set_open(bool,)"));

    // The lock waits for the door.
    let mut door = Server::door(DoorKind::Checkpoint, DoorPermissions::NONE);
    assert!(door.shot(config(|c| {
        c.checkpoints.lock.lock_chance = 100;
        c.checkpoints.lock.move_before_locking = true;
    })));
    assert!(!door.did("Door.lock(DoorLock,)") && door.did("Door.set_open(bool,)"));
}

#[test]
fn lockers_want_a_card() {
    let mut grid = Server::locker(LockerKind::WeaponGrid, false);
    assert!(!grid.shot(Config::default()) && grid.did("Locker.play_denied(u32,)"));
    let mut grid = grid.carrying(&[O5]);
    assert!(grid.shot(Config::default()));
    assert_eq!(grid.arguments::<(u32, (u32, bool))>("Locker.set_open(u32,bool,)"), (LOCKER.0, (1, true)));
    assert!(!grid.shot(config(|c| c.weapon_grid_lockers.remote_keycard = false)));
    // What anybody can open needs none.
    let mut free = Server::locker(LockerKind::WeaponGrid, false);
    free.answer("Locker.permissions(u32,)DoorPermissions", (LOCKER.0, (1u32,)), DoorPermissions::NONE);
    assert!(free.shot(Config::default()));

    let mut glass = Server::locker(LockerKind::Pedestal, false).carrying(&[O5]);
    assert!(!glass.shot(Config::default()) && glass.changes.is_empty());
    assert!(glass.shot(config(|c| c.bulletproof_lockers.only_keypad = false)));
    assert!(Server::locker(LockerKind::Pedestal, true).carrying(&[O5]).shot(Config::default()));
    for ignored in [LockerKind::Standard, LockerKind::WallCabinet, LockerKind::Personnel, LockerKind::MicroHid] {
        assert!(!Server::locker(ignored, false).bypass().shot(Config::default()));
    }
}

#[test]
fn lifts_go_to_the_next_level() {
    let mut lift = Server::with(Target::ElevatorPanel(LIFT));
    lift.answer("Elevator.levels()u32", (LIFT.0, ()), 2u32);
    lift.answer("Elevator.level()u32", (LIFT.0, ()), 1u32);
    assert!(!lift.shot(Config::default()), "it is moving");
    lift.answer("Elevator.is_ready()bool", (LIFT.0, ()), true);
    assert!(lift.shot(Config::default()));
    assert_eq!(lift.arguments::<(u32, (u32,))>("Elevator.send(u32,)"), (LIFT.0, (0,)));
    assert!(!lift.shot(config(|c| c.elevators.lock.lock_chance = 100)));
    assert!(lift.did("Elevator.lock(DoorLock,)"));
    lift.answer("Elevator.locks()DoorLock", (LIFT.0, ()), DoorLock::ADMIN);
    assert!(!lift.shot(Config::default()));
}

type Thrown = (u32, u16, ItemType, Vec3, Vec3, Option<Player>, Option<f32>);
const THROW: &str = "map::spawn_projectile(u32,u16,ItemType,Vec3,Vec3,Option<Player>,Option<f32>,)";

#[test]
fn grenades_go_off() {
    let mut grenade = Server::pickup(ItemType::GrenadeHE);
    assert!(grenade.shot(Config::default()) && grenade.did("Pickup.destroy()"));
    let (_, _, kind, _, velocity, owner, fuse) = grenade.arguments::<Thrown>(THROW);
    assert_eq!((kind, owner, fuse), (ItemType::GrenadeHE, Some(PLAYER), None));
    assert!((velocity.length() - 0.04).abs() < 1e-5, "{velocity:?}");

    assert!(grenade.shot(config(|c| {
        c.frag_grenades.custom_fuse_time_chance = 100;
        c.frag_grenades.additional_velocity = true;
        c.frag_grenades.scale_with_penetration = true;
    })));
    let (.., velocity, _, fuse) = grenade.arguments::<Thrown>(THROW);
    assert_eq!(fuse, Some(SHORTEST_FUSE));
    assert!((velocity.length() - 7.5 * 0.6 * 7.5 * 0.04).abs() < 1e-4, "{velocity:?}");

    grenade.answer("Pickup.is_live()bool", (THING.0, ()), true);
    assert!(!grenade.shot(Config::default()) && grenade.changes.is_empty());
    assert!(!Server::pickup(ItemType::Medkit).shot(Config::default()));
    let mut vase = Server::pickup(ItemType::SCP244b);
    assert!(vase.shot(Config::default()) && vase.did("Pickup.shatter()"));
    assert!(!vase.shot(config(|c| c.scp244.minimum_penetration = 90.)));
}

#[test]
fn the_warhead_starts_when_everything_is_ready() {
    let mut button = Server::with(Target::WarheadStart);
    assert!(!button.shot(Config::default()));
    button.answer("warhead::is_unlocked()bool", (), true);
    assert!(!button.shot(Config::default()));
    button.answer("warhead::lever()bool", (), true);
    assert!(button.shot(Config::default()) && button.did("warhead::start()"));
    // The buttons have their own settings.
    assert!(button.shot(config(|c| c.nuke_cancel_button.is_enabled = false)));
    assert!(!button.shot(config(|c| c.nuke_start_button.is_enabled = false)));
    button.answer("warhead::cooldown()f32", (), 3f32);
    assert!(!button.shot(Config::default()));

    let mut button = Server::with(Target::WarheadStop);
    assert!(!button.shot(Config::default()));
    button.answer("warhead::is_started()bool", (), true);
    assert!(button.shot(Config::default()) && button.did("warhead::stop()"));
}
