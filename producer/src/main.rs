use chrono::Utc;
use gstc_api::model::dock::DockingEventApi;
use log::{error, info, warn};
use rand::{random_range, seq::IndexedRandom};
use reqwest::Client;
use std::{collections::BTreeSet, fmt::Display, time::Duration};

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    env_logger::init();

    let mut ship_jobs = vec![];
    let mut ship_names = vec![];
    for _ in 0..4000 {
        let ship_name = random_ship_name(&ship_names);
        ship_names.push(ship_name.clone());
        let ship = ShipRoute::new(ship_name, get_random_port());
        ship_jobs.push(tokio::spawn(ship_worker(ship)));
    }
    for job in ship_jobs {
        job.await.ok();
    }
}

fn random_ship_name(invalid_list: &[String]) -> String {
    fn gen_name() -> String {
        const SHIP_PREFIXES: [&str; 8] = ["ss", "dss", "css", "slf", "slv", "dsv", "csv", "cs"];
        format!(
            "{}-{}",
            SHIP_PREFIXES.choose(&mut rand::rng()).unwrap(),
            random_range(0..=1000)
        )
    }

    loop {
        let name = gen_name();
        if !invalid_list.contains(&name) {
            return name;
        }
    }
}

async fn ship_worker(mut ship: ShipRoute) {
    loop {
        ship.walk_path().await;
    }
}

async fn post_docking_event(event: DockingEventApi) {
    let reqwest = Client::new();
    reqwest
        .post("http://localhost:8811/docking_event")
        .json(&event)
        .send()
        .await
        .inspect_err(|e| {
            error!("{e:?}");
        })
        .inspect(|r| {
            if !r.status().is_success() {
                warn!("failed to post docking event: {}", r.status().as_u16());
            }
        })
        .ok();
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Port {
    MartianFederation,
    TerranConglomerate,
    SolarisResearchOutpost,
    JupiterRingworld,
    LunarDeepspaceMonitoring,
    FunnyNameHere,
}

impl Display for Port {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Port::MartianFederation => "MartianFederation",
                Port::TerranConglomerate => "TerranConglomerate",
                Port::SolarisResearchOutpost => "SolarisResearchOutpost",
                Port::JupiterRingworld => "JupiterRingworld",
                Port::LunarDeepspaceMonitoring => "LunarDeepspaceMonitoring",
                Port::FunnyNameHere => "FunnyNameHere",
            }
        )
    }
}

pub fn get_random_port() -> Port {
    let ports = [
        Port::MartianFederation,
        Port::TerranConglomerate,
        Port::SolarisResearchOutpost,
        Port::JupiterRingworld,
        Port::LunarDeepspaceMonitoring,
        Port::FunnyNameHere,
    ];
    *ports.choose(&mut rand::rng()).unwrap()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cargo {
    Food,
    Water,
    Oxygen,
    Medical,
    Electronics,
    Weapons,
    // Illegals
    Phoron,
    Spice,
    DegenerateMatter,
    AlienLifeform,
    Stellarite,
    Unknown,
}

impl Display for Cargo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Cargo::Food => "Food",
                Cargo::Water => "Water",
                Cargo::Oxygen => "Oxygen",
                Cargo::Medical => "Medical",
                Cargo::Electronics => "Electronics",
                Cargo::Weapons => "Weapons",
                Cargo::Phoron => "Phoron",
                Cargo::Spice => "Spice",
                Cargo::DegenerateMatter => "DegenerateMatter",
                Cargo::AlienLifeform => "AlienLifeform",
                Cargo::Stellarite => "Stellarite",
                Cargo::Unknown => "Unknown",
            }
        )
    }
}

impl Port {
    pub fn get_time_to_travel_to(&self, other: Port) -> Duration {
        if *self == other {
            return Duration::from_secs(0);
        }
        if *self > other {
            return other.get_time_to_travel_to(*self);
        }
        Duration::from_secs(random_range(10..=15))
        // Duration::from_secs(random_range(match (self, other) {
        //     (Port::MartianFederation, Port::TerranConglomerate) => 10..=15,
        //     (Port::MartianFederation, Port::SolarisResearchOutpost) => 20..=25,
        //     (Port::MartianFederation, Port::JupiterRingworld) => 50..=60,
        //     (Port::MartianFederation, Port::LunarDeepspaceMonitoring) => 30..=40,
        //     (Port::MartianFederation, Port::FunnyNameHere) => 10..=15,
        //     (Port::TerranConglomerate, Port::SolarisResearchOutpost) => 10..=15,
        //     (Port::TerranConglomerate, Port::JupiterRingworld) => 10..=15,
        //     (Port::TerranConglomerate, Port::LunarDeepspaceMonitoring) => 10..=15,
        //     (Port::TerranConglomerate, Port::FunnyNameHere) => 10..=15,
        //     (Port::SolarisResearchOutpost, Port::JupiterRingworld) => 10..=15,
        //     (Port::SolarisResearchOutpost, Port::LunarDeepspaceMonitoring) => 10..=15,
        //     (Port::SolarisResearchOutpost, Port::FunnyNameHere) => 10..=15,
        //     (Port::JupiterRingworld, Port::LunarDeepspaceMonitoring) => 10..=15,
        //     (Port::JupiterRingworld, Port::FunnyNameHere) => 10..=15,
        //     (Port::LunarDeepspaceMonitoring, Port::FunnyNameHere) => 10..=15,
        //     _ => unreachable!(),
        // }))
    }

    pub fn get_cargo_chance(&self) -> u8 {
        match self {
            Port::MartianFederation => 25,
            Port::TerranConglomerate => 50,
            Port::SolarisResearchOutpost => 25,
            Port::JupiterRingworld => 25,
            Port::LunarDeepspaceMonitoring => 25,
            Port::FunnyNameHere => 75,
        }
    }

    pub fn get_possible_cargo(&self) -> Vec<Cargo> {
        match self {
            Port::MartianFederation => vec![Cargo::Food, Cargo::Water, Cargo::Oxygen],
            Port::TerranConglomerate => vec![Cargo::Water, Cargo::Oxygen, Cargo::Medical],
            Port::SolarisResearchOutpost => vec![Cargo::Oxygen, Cargo::Medical, Cargo::Electronics],
            Port::JupiterRingworld => vec![Cargo::Medical, Cargo::Electronics, Cargo::Weapons],
            Port::LunarDeepspaceMonitoring => {
                vec![Cargo::Electronics, Cargo::Weapons, Cargo::Food]
            }
            Port::FunnyNameHere => vec![Cargo::Weapons, Cargo::Food, Cargo::Water],
        }
    }

    pub fn get_illegal_cargo_change(&self) -> u8 {
        match self {
            Port::MartianFederation => 2,
            Port::TerranConglomerate => 4,
            Port::SolarisResearchOutpost => 2,
            Port::JupiterRingworld => 2,
            Port::LunarDeepspaceMonitoring => 2,
            Port::FunnyNameHere => 10,
        }
    }

    pub fn get_possible_cargo_illegal(&self) -> Cargo {
        match self {
            Port::MartianFederation => Cargo::Phoron,
            Port::TerranConglomerate => Cargo::Spice,
            Port::SolarisResearchOutpost => Cargo::DegenerateMatter,
            Port::JupiterRingworld => Cargo::AlienLifeform,
            Port::LunarDeepspaceMonitoring => Cargo::Stellarite,
            Port::FunnyNameHere => Cargo::Unknown,
        }
    }

    pub fn get_wanted_cargo(&self) -> Vec<Cargo> {
        match self {
            Port::MartianFederation => vec![Cargo::Medical, Cargo::Electronics],
            Port::TerranConglomerate => vec![Cargo::Electronics, Cargo::Weapons],
            Port::SolarisResearchOutpost => vec![Cargo::Weapons, Cargo::Food],
            Port::JupiterRingworld => vec![Cargo::Food, Cargo::Water],
            Port::LunarDeepspaceMonitoring => vec![Cargo::Water, Cargo::Oxygen],
            Port::FunnyNameHere => vec![Cargo::Oxygen, Cargo::Medical],
        }
    }

    pub fn get_random_cargo(&self) -> Option<Cargo> {
        let illegal_chance = self.get_illegal_cargo_change();
        if random_range(0..100) < illegal_chance {
            return Some(self.get_possible_cargo_illegal());
        }
        if random_range(0..100) < self.get_cargo_chance() {
            return Some(*self.get_possible_cargo().choose(&mut rand::rng()).unwrap());
        }
        None
    }
}

struct ShipRoute {
    ship_id: String,
    current: Port,
    crew: u8,
    full_path: Vec<Port>,
    traveled_path: Vec<Port>,
    remaining_path: Vec<Port>,
    current_cargo: BTreeSet<Cargo>,
}

impl ShipRoute {
    pub fn new(name: String, origin: Port) -> Self {
        Self {
            ship_id: name,
            current: origin,
            full_path: vec![],
            traveled_path: vec![],
            remaining_path: vec![],
            current_cargo: BTreeSet::new(),
            crew: random_range(u8::MIN..=u8::MAX),
        }
    }

    pub fn generate_path(&mut self) {
        if !self.remaining_path.is_empty() {
            warn!("attempted to generate path twice");
            return;
        }

        let mut path = vec![self.current];
        for _ in 0..=random_range(3..=10) {
            let new_port = get_random_port();
            if path.last().is_none_or(|l| *l != new_port) {
                path.push(new_port);
            }
        }
        self.full_path = path.clone();
        self.traveled_path.clear();
        self.remaining_path = path.iter().skip(1).cloned().collect();
        self.current_cargo = BTreeSet::new();
        if let Some(c) = self.current.get_random_cargo() {
            self.current_cargo.insert(c);
        }
    }

    fn generate_docking_event(&mut self, port: Port) -> DockingEventApi {
        DockingEventApi {
            ship_id: self.ship_id.clone(),
            port_id: port.to_string(),
            cargo_manifest: self.current_cargo.iter().map(|v| v.to_string()).collect(),
            crew_count: self.crew as i64,
            arrival_time: Utc::now().naive_utc(),
            previous_ports: self.traveled_path.iter().map(|v| v.to_string()).collect(),
        }
    }

    pub async fn walk_path(&mut self) {
        if self.remaining_path.is_empty() {
            self.generate_path();
        }
        let next_port = self.remaining_path.remove(0);
        if next_port == self.current {
            panic!("next_port == self.current");
        }
        let sleep_time = self.current.get_time_to_travel_to(next_port);
        info!(
            "{}: {}s -> {}",
            self.ship_id,
            sleep_time.as_secs(),
            next_port
        );
        tokio::time::sleep(sleep_time).await;
        let docking_event = self.generate_docking_event(next_port);
        post_docking_event(docking_event).await;
        self.traveled_path.push(next_port);
        self.current = next_port;
        self.current_cargo
            .retain(|c| !self.current.get_wanted_cargo().contains(c));
        self.current_cargo
            .remove(&self.current.get_possible_cargo_illegal());
        if let Some(c) = self.current.get_random_cargo() {
            self.current_cargo.insert(c);
        }
    }
}
