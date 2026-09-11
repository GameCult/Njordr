//! Njörðr's engine: the state document and, in later cuts, the pure step
//! function over it. This crate performs no I/O, reads no environment, holds
//! no port, and knows nothing of the shell that feeds it. Everything here is
//! data the spec names (`docs/architecture/njordr.md`); everything derived
//! (a price, a product's properties, a rarity) is computed and never stored.
//!
//! This cut carries the seven nouns and the policies as typed state, plus the
//! one validation the generation plan needs before any step function exists:
//! a catalog whose references all resolve. The step function, the ledgers'
//! conservation, the quote function, and replay are the next cuts, and each
//! arrives with its fixture.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Authored names. Ids minted by the engine are sequence numbers so replay
/// mints the same ids; authored ids are strings the world chose.
macro_rules! authored_id {
    ($name:ident) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);
    };
}
macro_rules! minted_id {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub u64);
    };
}

authored_id!(DimensionId);
authored_id!(MaterialId);
authored_id!(ClassId);
authored_id!(RecipeId);
authored_id!(PlaceId);
authored_id!(RouteId);
authored_id!(HolderId);
authored_id!(MarketId);
authored_id!(SourceId);
minted_id!(LotId);
minted_id!(RunId);
minted_id!(ShipmentId);

/// A conserved count. Unsigned, checked, unitless: the unit is the material's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Quantity(pub u64);

/// Simulation time, in the world's own ticks. Deterministic by construction:
/// the engine never reads a clock; it is told the time with each event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Time(pub u64);

/// A dimension is a property axis or an operating condition, with a unit tag.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Dimension {
    Property { unit: String },
    Condition { unit: String },
}

/// A property value is a scalar or a curve over one condition dimension.
/// Points are ordered by condition; evaluation is piecewise linear and clamps
/// to the end values, the shape Aetheria's heat performance curve already has.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "value", rename_all = "snake_case")]
pub enum PropertyValue {
    Scalar { at: f64 },
    Curve { over: DimensionId, points: Vec<(f64, f64)> },
}

pub type Properties = BTreeMap<DimensionId, PropertyValue>;

/// A class of stuff with authored properties. A produced material's
/// properties are derived from its lot and are never stored here.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Material {
    pub class: ClassId,
    pub properties: Properties,
}

/// Where a lot begins: a deposit with a remaining quantity and a yield rate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub place: PlaceId,
    pub material: MaterialId,
    pub remaining: Quantity,
    pub yield_per_tick: Quantity,
}

/// How a lot came to be. Permanent; a seizure is in it forever.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "origin", rename_all = "snake_case")]
pub enum Provenance {
    Extracted { source: SourceId, at: Time },
    Produced { run: RunId, inputs: Vec<LotId>, at: Time },
    Seized { shipment: ShipmentId, by: HolderId, at: Time },
}

/// A quantity of one material at one place with one provenance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lot {
    pub material: MaterialId,
    pub quantity: Quantity,
    pub place: PlaceId,
    pub holder: Holder,
    pub provenance: Provenance,
}

/// Who holds a lot. A shipment holds its lots in transit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "held_by", rename_all = "snake_case")]
pub enum Holder {
    Subject { id: HolderId },
    Shipment { id: ShipmentId },
    Market { id: MarketId },
}

/// A bound on one dimension, optionally required across an envelope of one
/// condition dimension (so a curve-valued property must clear the bound at
/// every point of the envelope, not merely somewhere).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Requirement {
    pub dimension: DimensionId,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub envelope: Option<Envelope>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub condition: DimensionId,
    pub from: f64,
    pub to: f64,
}

/// A functional slot in a recipe, filled by any lot meeting its requirements.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Role {
    pub name: String,
    pub quantity: Quantity,
    pub requirements: Vec<Requirement>,
}

/// How one output dimension reads the lot filling a role.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Derivation {
    pub output: DimensionId,
    pub from_role: String,
    pub from_dimension: DimensionId,
}

/// A transformation stated as roles. `process` is the facility's requirements.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub roles: Vec<Role>,
    pub process: Vec<Requirement>,
    pub output_class: ClassId,
    pub output_quantity: Quantity,
    pub derivations: Vec<Derivation>,
    pub ticks: u64,
}

/// A facility is a lot with process properties; this row binds the two.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Facility {
    pub lot: LotId,
    pub place: PlaceId,
    pub owner: HolderId,
}

/// One step of the tech tree: knowing `from` and running `research` may
/// unlock `unlocks`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiscoveryEdge {
    pub from: Vec<RecipeId>,
    pub research: RecipeId,
    pub unlocks: RecipeId,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub from: PlaceId,
    pub to: PlaceId,
    pub cost_ticks: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ShipmentStatus {
    InTransit,
    Arrived { at: Time },
    Lost { at: Time, to: HolderId },
}

/// A lot in motion. In transit, the shipment holds its lots.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shipment {
    pub lots: Vec<LotId>,
    pub carrier: HolderId,
    pub route: RouteId,
    pub departed: Time,
    pub speed_ticks_per_cost: u64,
    pub status: ShipmentStatus,
}

/// A consumption rate and a reserve target for one class at one market.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DemandRow {
    pub class: ClassId,
    pub consumed_per_tick: Quantity,
    pub reserve_target: Quantity,
}

/// What a market does with a lot by its provenance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "admission", rename_all = "snake_case")]
pub enum Admission {
    /// Refuse a seizure at any depth.
    Strict,
    /// Look `depth` levels into provenance; refuse a seizure found there.
    Lax { depth: u32 },
    /// Accept anything; discount seized lots by `seized_discount` in [0, 1].
    Permissive { seized_discount: f64 },
}

/// A place-bound market: a reserve per class under a logarithmic market
/// scoring rule with liquidity `b`, authored demand rows, and an admission
/// policy. Prices are never stored; they are the quote function over this.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Market {
    pub place: PlaceId,
    pub liquidity_b: f64,
    pub reserves: BTreeMap<ClassId, Quantity>,
    pub demand: Vec<DemandRow>,
    pub admission: Admission,
}

/// A carrier's data: known routes, capacity, classes, margin, and a risk term
/// per route that rises with seizures and decays with time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CarrierPolicy {
    pub home: MarketId,
    pub routes: BTreeSet<RouteId>,
    pub capacity: Quantity,
    pub classes: BTreeSet<ClassId>,
    pub min_margin: f64,
    pub risk: BTreeMap<RouteId, f64>,
    pub risk_decay_per_tick: f64,
}

/// A producer's data: a facility, the recipes it may run, and a margin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProducerPolicy {
    pub facility: LotId,
    pub recipes: BTreeSet<RecipeId>,
    pub min_margin: f64,
}

/// The engine's whole state at one revision. Everything the spec names as
/// owned is here; nothing derived is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct EngineState {
    pub revision: u64,
    pub now: Time,
    pub dimensions: BTreeMap<DimensionId, Dimension>,
    pub materials: BTreeMap<MaterialId, Material>,
    pub sources: BTreeMap<SourceId, Source>,
    pub places: BTreeSet<PlaceId>,
    pub routes: BTreeMap<RouteId, Route>,
    pub recipes: BTreeMap<RecipeId, Recipe>,
    pub discovery: Vec<DiscoveryEdge>,
    pub known: BTreeMap<HolderId, BTreeSet<RecipeId>>,
    pub lots: BTreeMap<LotId, Lot>,
    pub facilities: BTreeMap<LotId, Facility>,
    pub shipments: BTreeMap<ShipmentId, Shipment>,
    pub markets: BTreeMap<MarketId, Market>,
    pub carriers: BTreeMap<HolderId, CarrierPolicy>,
    pub producers: BTreeMap<HolderId, ProducerPolicy>,
    pub next_lot: u64,
    pub next_run: u64,
    pub next_shipment: u64,
}

impl Default for Time {
    fn default() -> Self {
        Time(0)
    }
}

/// A catalog reference that does not resolve. The generation plan refuses a
/// catalog on the first of these; the step function assumes none exist.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CatalogError {
    #[error("{site} names dimension `{dimension}`, which is not declared")]
    UnknownDimension { site: String, dimension: String },
    #[error("{site} uses `{dimension}` as a condition, but it is a property")]
    NotACondition { site: String, dimension: String },
    #[error("{site} names material `{material}`, which is not declared")]
    UnknownMaterial { site: String, material: String },
    #[error("{site} names place `{place}`, which is not declared")]
    UnknownPlace { site: String, place: String },
    #[error("{site} names route `{route}`, which is not declared")]
    UnknownRoute { site: String, route: String },
    #[error("{site} names recipe `{recipe}`, which is not declared")]
    UnknownRecipe { site: String, recipe: String },
    #[error("recipe `{recipe}` derives from role `{role}`, which it does not declare")]
    UnknownRole { recipe: String, role: String },
    #[error("{site} names market `{market}`, which is not declared")]
    UnknownMarket { site: String, market: String },
    #[error("{site} names lot {lot}, which does not exist")]
    UnknownLot { site: String, lot: u64 },
}

impl EngineState {
    /// Every authored reference resolves, and every curve and envelope runs
    /// over a condition. This is the first gate of the generation plan and
    /// the precondition of every later function; nothing here reads a
    /// quantity or a price.
    pub fn validate_catalog(&self) -> Result<(), CatalogError> {
        let dim = |site: String, id: &DimensionId| -> Result<&Dimension, CatalogError> {
            self.dimensions.get(id).ok_or_else(|| CatalogError::UnknownDimension {
                site,
                dimension: id.0.clone(),
            })
        };
        let condition = |site: String, id: &DimensionId| -> Result<(), CatalogError> {
            match dim(site.clone(), id)? {
                Dimension::Condition { .. } => Ok(()),
                Dimension::Property { .. } => Err(CatalogError::NotACondition {
                    site,
                    dimension: id.0.clone(),
                }),
            }
        };
        let requirement = |site: String, requirement: &Requirement| -> Result<(), CatalogError> {
            dim(site.clone(), &requirement.dimension)?;
            if let Some(envelope) = &requirement.envelope {
                condition(site, &envelope.condition)?;
            }
            Ok(())
        };
        let place = |site: String, id: &PlaceId| -> Result<(), CatalogError> {
            if self.places.contains(id) {
                Ok(())
            } else {
                Err(CatalogError::UnknownPlace {
                    site,
                    place: id.0.clone(),
                })
            }
        };
        let recipe_ref = |site: String, id: &RecipeId| -> Result<(), CatalogError> {
            if self.recipes.contains_key(id) {
                Ok(())
            } else {
                Err(CatalogError::UnknownRecipe {
                    site,
                    recipe: id.0.clone(),
                })
            }
        };
        let lot_ref = |site: String, id: LotId| -> Result<(), CatalogError> {
            if self.lots.contains_key(&id) {
                Ok(())
            } else {
                Err(CatalogError::UnknownLot { site, lot: id.0 })
            }
        };

        for (id, material) in &self.materials {
            for (dimension, value) in &material.properties {
                let site = format!("material `{}`", id.0);
                dim(site.clone(), dimension)?;
                if let PropertyValue::Curve { over, .. } = value {
                    condition(site, over)?;
                }
            }
        }
        for (id, source) in &self.sources {
            let site = format!("source `{}`", id.0);
            place(site.clone(), &source.place)?;
            if !self.materials.contains_key(&source.material) {
                return Err(CatalogError::UnknownMaterial {
                    site,
                    material: source.material.0.clone(),
                });
            }
        }
        for (id, route) in &self.routes {
            let site = format!("route `{}`", id.0);
            place(site.clone(), &route.from)?;
            place(site, &route.to)?;
        }
        for (id, recipe) in &self.recipes {
            let site = format!("recipe `{}`", id.0);
            for role in &recipe.roles {
                for r in &role.requirements {
                    requirement(format!("{site} role `{}`", role.name), r)?;
                }
            }
            for r in &recipe.process {
                requirement(format!("{site} process"), r)?;
            }
            for derivation in &recipe.derivations {
                dim(site.clone(), &derivation.output)?;
                dim(site.clone(), &derivation.from_dimension)?;
                if !recipe.roles.iter().any(|role| role.name == derivation.from_role) {
                    return Err(CatalogError::UnknownRole {
                        recipe: id.0.clone(),
                        role: derivation.from_role.clone(),
                    });
                }
            }
        }
        for (index, edge) in self.discovery.iter().enumerate() {
            let site = format!("discovery edge {index}");
            for from in &edge.from {
                recipe_ref(site.clone(), from)?;
            }
            recipe_ref(site.clone(), &edge.research)?;
            recipe_ref(site, &edge.unlocks)?;
        }
        for (holder, recipes) in &self.known {
            for recipe in recipes {
                recipe_ref(format!("holder `{}` knowledge", holder.0), recipe)?;
            }
        }
        for (id, lot) in &self.lots {
            let site = format!("lot {}", id.0);
            place(site.clone(), &lot.place)?;
            if !self.materials.contains_key(&lot.material) {
                return Err(CatalogError::UnknownMaterial {
                    site,
                    material: lot.material.0.clone(),
                });
            }
        }
        for (lot, facility) in &self.facilities {
            let site = format!("facility on lot {}", lot.0);
            lot_ref(site.clone(), *lot)?;
            place(site, &facility.place)?;
        }
        for (id, shipment) in &self.shipments {
            let site = format!("shipment {}", id.0);
            if !self.routes.contains_key(&shipment.route) {
                return Err(CatalogError::UnknownRoute {
                    site,
                    route: shipment.route.0.clone(),
                });
            }
            for lot in &shipment.lots {
                lot_ref(site.clone(), *lot)?;
            }
        }
        for (id, market) in &self.markets {
            place(format!("market `{}`", id.0), &market.place)?;
        }
        for (holder, carrier) in &self.carriers {
            let site = format!("carrier `{}`", holder.0);
            if !self.markets.contains_key(&carrier.home) {
                return Err(CatalogError::UnknownMarket {
                    site,
                    market: carrier.home.0.clone(),
                });
            }
            for route in carrier.routes.iter().chain(carrier.risk.keys()) {
                if !self.routes.contains_key(route) {
                    return Err(CatalogError::UnknownRoute {
                        site,
                        route: route.0.clone(),
                    });
                }
            }
        }
        for (holder, producer) in &self.producers {
            let site = format!("producer `{}`", holder.0);
            lot_ref(site.clone(), producer.facility)?;
            for recipe in &producer.recipes {
                recipe_ref(site.clone(), recipe)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> DimensionId {
        DimensionId(s.into())
    }

    /// The spec's pipeline fixture, as far as this cut can state it: copper,
    /// aluminium, and gold conductors; a vapour-chamber part whose capacity is
    /// a curve over temperature; a thruster recipe with a spreader role and a
    /// hot variant; two markets on one route with a strict and a permissive
    /// admission. Later cuts run it; this one proves it is a well-formed
    /// state document.
    pub(crate) fn fixture() -> EngineState {
        let mut state = EngineState::default();
        for (name, kind) in [
            ("thermal_conductivity", Dimension::Property { unit: "W/m·K".into() }),
            ("heat_transfer_capacity", Dimension::Property { unit: "W".into() }),
            ("density", Dimension::Property { unit: "kg/m³".into() }),
            ("precision", Dimension::Property { unit: "ratio".into() }),
            ("cooling", Dimension::Property { unit: "W".into() }),
            ("temperature", Dimension::Condition { unit: "K".into() }),
        ] {
            state.dimensions.insert(d(name), kind);
        }
        let metal = |k: f64, rho: f64| Material {
            class: ClassId("conductor".into()),
            properties: BTreeMap::from([
                (d("thermal_conductivity"), PropertyValue::Scalar { at: k }),
                (d("heat_transfer_capacity"), PropertyValue::Scalar { at: k }),
                (d("density"), PropertyValue::Scalar { at: rho }),
            ]),
        };
        state.materials.insert(MaterialId("copper".into()), metal(400.0, 8960.0));
        state.materials.insert(MaterialId("aluminium".into()), metal(237.0, 2700.0));
        state.materials.insert(MaterialId("gold".into()), metal(315.0, 19300.0));
        state.materials.insert(
            MaterialId("vapour_chamber".into()),
            Material {
                class: ClassId("spreader_part".into()),
                properties: BTreeMap::from([
                    (
                        d("heat_transfer_capacity"),
                        PropertyValue::Curve {
                            over: d("temperature"),
                            points: vec![(250.0, 0.0), (300.0, 900.0), (400.0, 900.0), (450.0, 0.0)],
                        },
                    ),
                    (d("density"), PropertyValue::Scalar { at: 1200.0 }),
                ]),
            },
        );
        state.materials.insert(
            MaterialId("lathe".into()),
            Material {
                class: ClassId("facility".into()),
                properties: BTreeMap::from([(d("precision"), PropertyValue::Scalar { at: 0.9 })]),
            },
        );
        for place in ["sere_steps", "high_gate"] {
            state.places.insert(PlaceId(place.into()));
        }
        state.routes.insert(
            RouteId("sere_run".into()),
            Route { from: PlaceId("sere_steps".into()), to: PlaceId("high_gate".into()), cost_ticks: 10 },
        );
        state.sources.insert(
            SourceId("copper_vein".into()),
            Source {
                place: PlaceId("high_gate".into()),
                material: MaterialId("copper".into()),
                remaining: Quantity(10_000),
                yield_per_tick: Quantity(5),
            },
        );
        let spreader = |lo: f64, hi: f64| Role {
            name: "spreader".into(),
            quantity: Quantity(1),
            requirements: vec![
                Requirement {
                    dimension: d("heat_transfer_capacity"),
                    min: Some(100.0),
                    max: None,
                    envelope: Some(Envelope { condition: d("temperature"), from: lo, to: hi }),
                },
                Requirement { dimension: d("density"), min: None, max: Some(3000.0), envelope: None },
            ],
        };
        let thruster = |lo: f64, hi: f64| Recipe {
            roles: vec![spreader(lo, hi)],
            process: vec![Requirement { dimension: d("precision"), min: Some(0.8), max: None, envelope: None }],
            output_class: ClassId("thruster".into()),
            output_quantity: Quantity(1),
            derivations: vec![Derivation {
                output: d("cooling"),
                from_role: "spreader".into(),
                from_dimension: d("heat_transfer_capacity"),
            }],
            ticks: 4,
        };
        state.recipes.insert(RecipeId("thruster_cool".into()), thruster(300.0, 400.0));
        state.recipes.insert(RecipeId("thruster_hot".into()), thruster(300.0, 500.0));
        state.markets.insert(
            MarketId("steps_market".into()),
            Market {
                place: PlaceId("sere_steps".into()),
                liquidity_b: 100.0,
                reserves: BTreeMap::from([(ClassId("conductor".into()), Quantity(200))]),
                demand: vec![DemandRow {
                    class: ClassId("thruster".into()),
                    consumed_per_tick: Quantity(1),
                    reserve_target: Quantity(20),
                }],
                admission: Admission::Strict,
            },
        );
        state.markets.insert(
            MarketId("gate_black".into()),
            Market {
                place: PlaceId("high_gate".into()),
                liquidity_b: 40.0,
                reserves: BTreeMap::new(),
                demand: Vec::new(),
                admission: Admission::Permissive { seized_discount: 0.4 },
            },
        );
        state.carriers.insert(
            HolderId("kestrel".into()),
            CarrierPolicy {
                home: MarketId("steps_market".into()),
                routes: BTreeSet::from([RouteId("sere_run".into())]),
                capacity: Quantity(50),
                classes: BTreeSet::from([ClassId("conductor".into())]),
                min_margin: 0.1,
                risk: BTreeMap::new(),
                risk_decay_per_tick: 0.01,
            },
        );
        state
    }

    #[test]
    fn the_fixture_is_a_well_formed_state_document() {
        let state = fixture();
        assert_eq!(state.validate_catalog(), Ok(()));
        let encoded = serde_json::to_string(&state).unwrap();
        let decoded: EngineState = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, state);
    }

    #[test]
    fn a_curve_over_a_property_and_a_dangling_reference_are_refused() {
        let mut state = fixture();
        state
            .materials
            .get_mut(&MaterialId("vapour_chamber".into()))
            .unwrap()
            .properties
            .insert(
                d("heat_transfer_capacity"),
                PropertyValue::Curve { over: d("density"), points: vec![(0.0, 1.0)] },
            );
        assert!(matches!(
            state.validate_catalog(),
            Err(CatalogError::NotACondition { .. })
        ));

        let mut state = fixture();
        state.recipes.get_mut(&RecipeId("thruster_hot".into())).unwrap().derivations[0].from_role =
            "housing".into();
        assert_eq!(
            state.validate_catalog(),
            Err(CatalogError::UnknownRole { recipe: "thruster_hot".into(), role: "housing".into() })
        );

        let mut state = fixture();
        state.carriers.get_mut(&HolderId("kestrel".into())).unwrap().routes.insert(RouteId("ghost_run".into()));
        assert!(matches!(state.validate_catalog(), Err(CatalogError::UnknownRoute { .. })));
    }
}
