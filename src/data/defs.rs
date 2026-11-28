//! Game data definitions loaded from JSON.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::engine::ResearchTree;

mod buildings;
mod contracts;
mod planets;
mod research;
mod seed_ship;

pub use buildings::*;
pub use contracts::*;
pub use planets::*;
pub use research::*;
pub use seed_ship::*;

#[derive(Debug, Clone)]
pub struct GameData {
    pub buildings: Vec<BuildingDef>,
    pub buildings_by_id: HashMap<String, BuildingDef>,
    pub terrain: Vec<TerrainDef>,
    pub terrain_by_id: HashMap<String, TerrainDef>,
    pub research: ResearchData,
    pub seed_ship: SeedShipData,
    pub planets: Vec<PlanetDef>,
    pub tutorial: Vec<TutorialStepDef>,
    pub directives: DirectiveDataFile,
    pub achievements: Vec<AchievementDef>,
    pub core_stages: Vec<CoreStageDef>,
}

struct DefinitionFiles {
    buildings: BuildingDataFile,
    terrain: TerrainDataFile,
    research: ResearchData,
    seed_ship: SeedShipData,
    planets: PlanetDataFile,
    tutorial: TutorialDataFile,
    directives: DirectiveDataFile,
    achievements: AchievementDataFile,
    core_stages: CoreStageDataFile,
}

impl GameData {
    pub fn load() -> Self {
        Self::try_load().unwrap_or_else(|error| panic!("game data load failed: {error}"))
    }

    fn try_load() -> Result<Self, String> {
        macro_rules! load_asset {
            ($path:literal) => {
                macroquad_toolkit::data_loader::load_json_with_fallback_sync(
                    concat!("assets/", $path),
                    &[PathBuf::from(concat!("assets/", $path))],
                    macroquad_toolkit::include_json_str!(concat!("../../assets/", $path)),
                )?
            };
        }
        Ok(Self::from_files(DefinitionFiles {
            buildings: load_asset!("buildings.json"),
            terrain: load_asset!("terrain.json"),
            research: load_asset!("research.json"),
            seed_ship: load_asset!("seed_ship.json"),
            planets: load_asset!("planets.json"),
            tutorial: load_asset!("tutorial.json"),
            directives: load_asset!("directives.json"),
            achievements: load_asset!("achievements.json"),
            core_stages: load_asset!("core_stages.json"),
        }))
    }

    fn from_files(files: DefinitionFiles) -> Self {
        let DefinitionFiles {
            buildings: building_file,
            terrain: terrain_file,
            research,
            seed_ship,
            planets: planet_file,
            tutorial: tutorial_file,
            directives,
            achievements: achievement_file,
            core_stages: core_stage_file,
        } = files;
        let mut buildings_by_id = HashMap::new();
        for def in &building_file.buildings {
            buildings_by_id.insert(def.id.clone(), def.clone());
        }

        let mut terrain_by_id = HashMap::new();
        for def in &terrain_file.terrain {
            terrain_by_id.insert(def.id.clone(), def.clone());
        }

        Self {
            buildings: building_file.buildings,
            buildings_by_id,
            terrain: terrain_file.terrain,
            terrain_by_id,
            research,
            seed_ship,
            planets: planet_file.planets,
            tutorial: tutorial_file.steps,
            directives,
            achievements: achievement_file.achievements,
            core_stages: core_stage_file.stages,
        }
    }

    pub fn building(&self, id: &str) -> &BuildingDef {
        self.buildings_by_id.get(id).unwrap_or_else(|| {
            panic!(
                "assets/buildings.json: missing building identifier \"{}\"",
                id
            )
        })
    }

    /// The world at this campaign slot.
    pub fn planet(&self, index: usize) -> &PlanetDef {
        self.planets
            .get(index)
            .unwrap_or_else(|| panic!("assets/planets.json: missing planet index {}", index))
    }

    pub fn terrain(&self, id: &str) -> &TerrainDef {
        self.terrain_by_id
            .get(id)
            .unwrap_or_else(|| panic!("assets/terrain.json: missing terrain identifier \"{}\"", id))
    }

    pub fn research_tree(&self) -> ResearchTree {
        ResearchTree::from_nodes(
            self.research
                .nodes
                .iter()
                .map(|node| node.to_node())
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests;
