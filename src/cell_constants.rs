// Cell membrane simulation constants
// Not yet integrated into the main game

use macroquad::prelude::*;

// =============================================================================
// VISUAL/RENDERING CONSTANTS
// =============================================================================

// Color constants for rendering
pub const LIPID_TAIL_COLOR: Color = Color::new(0.8, 0.6, 0.2, 1.0);  // Hydrophobic tail (orange/yellow)
pub const LIPID_HEAD_COLOR: Color = Color::new(0.3, 0.6, 1.0, 1.0);  // Hydrophilic head (blue)
pub const HEAD_ZONE_COLOR: Color = Color::new(1.0, 0.0, 0.0, 0.1);  // Head zone fill (transparent red)
pub const HEAD_ZONE_BORDER_COLOR: Color = Color::new(1.0, 0.0, 0.0, 0.3);  // Head zone border
pub const EXPANSION_ZONE_COLOR: Color = Color::new(0.0, 0.5, 1.0, 0.05);  // Expansion zone fill (transparent blue)
pub const EXPANSION_ZONE_BORDER_COLOR: Color = Color::new(0.0, 0.5, 1.0, 0.2);  // Expansion zone border

// Lipid component visuals
pub const LIPID_CIRCLE_RADIUS: f32 = 3.5;  // Radius of the lipid head (hydrophilic)
pub const LIPID_BAR_LENGTH: f32 = 4.4;  // Length of the lipid tail (hydrophobic)
pub const LIPID_BAR_WIDTH: f32 = 3.0;  // Width of the lipid tail

// Visual element sizes
pub const CENTER_MARKER_RADIUS: f32 = 3.0;  // Radius of center point markers
pub const LIPID_HEAD_OUTLINE_WIDTH: f32 = 0.1;  // Line width for lipid head circle outline
pub const EXPANSION_ZONE_BORDER_WIDTH: f32 = 1.5;  // Line width for expansion zone border
pub const HEAD_ZONE_BORDER_WIDTH: f32 = 1.0;  // Line width for head zone border

// =============================================================================
// MEMBRANE STRUCTURE
// =============================================================================

pub const INNER_MEMBRANE_RADIUS: f32 = 100.0;
pub const OUTER_MEMBRANE_RADIUS: f32 = 110.0;  // 5x closer to inner membrane (was 125.0)
pub const NUM_MEMBRANE_COMPONENTS: usize = 80;  // Number of lipid components in each membrane layer

// Ideal spacing between neighbors - calculated based on circumference / component count
pub const INNER_DESIRED_NEIGHBOR_DISTANCE: f32 = 3.28;
pub const OUTER_DESIRED_NEIGHBOR_DISTANCE: f32 = 3.41;

// =============================================================================
// HEAD/CORE PHYSICS
// =============================================================================

pub const HEAD_RADIUS: f32 = 40.0;  // Radius of the head zone around center (80.0 / 5)
pub const HEAD_PUSH_FORCE: f32 = 1500.0;  // How strongly the head pushes membrane components outward
pub const HEAD_ACCELERATION: f32 = 200.0;    // Head moves faster than center to lead
pub const HEAD_DAMPING: f32 = 0.96;          // Head damping
pub const HEAD_MAX_SPEED: f32 = 100.0;       // Maximum head velocity
pub const HEAD_STATIONARY_THRESHOLD: f32 = 20.0;  // Velocity below which head is considered stationary

// =============================================================================
// CENTER PHYSICS
// =============================================================================

pub const CENTER_FOLLOW_STRENGTH: f32 = 5.0; // How strongly center is pulled toward head
pub const CENTER_DAMPING: f32 = 0.95;        // Center velocity damping (more damping for biological feel)
pub const CENTER_MAX_SPEED: f32 = 150.0;     // Maximum center velocity (reduced for slower, cell-like motion)

// =============================================================================
// MEMBRANE PHYSICS
// =============================================================================

pub const DAMPING: f32 = 0.85;             // Velocity damping (0.0 = no damping, 1.0 = instant stop)
pub const NEIGHBOR_FORCE_STRENGTH: f32 = 2000.0;  // How strongly neighbors push/pull each other (high value makes membrane act like a continuous string)
pub const MEMBRANE_SEPARATION_FORCE: f32 = 1000.0;  // How strongly the inner and outer membranes repel each other to maintain minimum distance
pub const MEMBRANE_ALIGNMENT_FORCE: f32 = 2500.0;  // How strongly paired inner/outer components stay angularly aligned

// =============================================================================
// MEMBRANE FLOW
// =============================================================================

pub const MEMBRANE_FORWARD_FLOW_STRENGTH: f32 = 280.0;  // How strongly rear components flow forward during movement
pub const MEMBRANE_FLOW_SPEED: f32 = 0.5;  // Flow speed multiplier for membrane surface flow
pub const FLOW_DISTANCE_NORMALIZER: f32 = 1.0;  // Distance used to normalize flow factor (0-1 range)
pub const MAX_FLOW_FACTOR: f32 = 1.0;  // Maximum flow factor for membrane migration
pub const MOVEMENT_DIRECTION_THRESHOLD: f32 = 0.1;  // Minimum velocity to calculate movement direction

// =============================================================================
// EXPANSION/REFORMATION
// =============================================================================

pub const EXPANSION_GROWTH_RATE: f32 = 30.0;  // How fast the expansion radius grows (units per second)
pub const EXPANSION_PUSH_FORCE: f32 = 800.0;   // How strongly the expansion zone pushes membrane outward
pub const EXPANSION_INITIAL_RADIUS: f32 = 40.0;  // Starting radius when expansion begins
pub const EXPANSION_PERSIST_TIME: f32 = 1.5;  // How long expansion zone stays active after movement starts (seconds)
pub const STATIONARY_DELAY: f32 = 0.001;     // Seconds head must be stationary before reforming to circle

// =============================================================================
// INTERNAL ORGANELLES
// =============================================================================

// Nucleus
pub const NUCLEUS_RADIUS: f32 = 25.0;  // Radius of the nucleus
pub const NUCLEUS_COLOR: Color = Color::new(0.6, 0.3, 0.8, 0.8);  // Purple
pub const NUCLEUS_BORDER_COLOR: Color = Color::new(0.8, 0.5, 1.0, 1.0);  // Light purple
pub const NUCLEUS_BORDER_WIDTH: f32 = 2.0;

// Mitochondria
pub const NUM_MITOCHONDRIA: usize = 8;  // Number of mitochondria per cell
pub const MITOCHONDRIA_RADIUS: f32 = 8.0;  // Radius of each mitochondrion
pub const MITOCHONDRIA_COLOR: Color = Color::new(1.0, 0.4, 0.2, 0.9);  // Orange-red
pub const MITOCHONDRIA_ORBIT_RADIUS: f32 = 50.0;  // Distance from center
pub const MITOCHONDRIA_ROTATION_SPEED: f32 = 0.3;  // Rotation speed around center

// Ribosomes
pub const NUM_RIBOSOMES: usize = 20;  // Number of ribosomes
pub const RIBOSOME_RADIUS: f32 = 2.5;  // Radius of each ribosome
pub const RIBOSOME_COLOR: Color = Color::new(0.4, 0.8, 0.4, 0.7);  // Green
pub const RIBOSOME_ORBIT_RADIUS_MIN: f32 = 30.0;  // Minimum orbit radius
pub const RIBOSOME_ORBIT_RADIUS_MAX: f32 = 70.0;  // Maximum orbit radius

// =============================================================================
// ABSORPTION MECHANICS
// =============================================================================

pub const ABSORPTION_RANGE: f32 = 15.0;  // Distance from membrane to absorb particles
pub const ABSORPTION_PULL_FORCE: f32 = 500.0;  // Force pulling particles toward membrane
pub const PARTICLE_DIGESTION_TIME: f32 = 2.0;  // Time to digest absorbed particle (seconds)
pub const ENERGY_PER_PROTON: f32 = 50.0;  // Energy gained per absorbed proton
pub const MASS_PER_PROTON: f32 = 1.0;  // Mass gained per absorbed proton

// =============================================================================
// GROWTH MECHANICS
// =============================================================================

pub const INITIAL_CELL_ENERGY: f32 = 500.0;  // Starting energy for new cells
pub const INITIAL_CELL_MASS: f32 = 100.0;  // Starting mass for new cells
pub const GROWTH_ENERGY_COST: f32 = 10.0;  // Energy consumed per unit of growth
pub const GROWTH_RATE: f32 = 2.0;  // Radius growth rate (units per second when growing)
pub const MAX_CELL_RADIUS: f32 = 200.0;  // Maximum cell radius before forced division
pub const METABOLISM_RATE: f32 = 5.0;  // Energy consumed per second (passive)

// =============================================================================
// CELL DIVISION (MITOSIS)
// =============================================================================

pub const DIVISION_SIZE_THRESHOLD: f32 = 150.0;  // Minimum radius to divide
pub const DIVISION_ENERGY_THRESHOLD: f32 = 1000.0;  // Minimum energy to divide
pub const DIVISION_ENERGY_COST: f32 = 400.0;  // Energy consumed during division
pub const DIVISION_SEPARATION_FORCE: f32 = 800.0;  // Force pushing daughter cells apart
pub const DIVISION_SEPARATION_TIME: f32 = 1.5;  // Duration of separation phase (seconds)

// =============================================================================
// PHYSICS INTEGRATION
// =============================================================================

pub const RING_DAMAGE_PER_HIT: f32 = 5.0;  // Damage from ring collision
pub const RING_ENERGY_ABSORPTION: f32 = 2.0;  // Energy absorbed from ring collision
pub const ATOM_ABSORPTION_BONUS: f32 = 20.0;  // Extra energy from absorbing atoms
pub const CELL_RING_PUSH_FORCE: f32 = 300.0;  // Force from rings pushing membrane

// =============================================================================
// ENVIRONMENT INTERACTIONS
// =============================================================================

// Chemical gradient
pub const GRADIENT_ENABLED: bool = true;
pub const GRADIENT_CENTER: (f32, f32) = (640.0, 360.0);  // Center of nutrient gradient (screen center)
pub const GRADIENT_STRENGTH: f32 = 50.0;  // Force strength from gradient
pub const GRADIENT_MAX_DISTANCE: f32 = 500.0;  // Distance at which gradient has no effect

// Obstacles
pub const NUM_OBSTACLES: usize = 5;  // Number of circular obstacles
pub const OBSTACLE_RADIUS_MIN: f32 = 30.0;
pub const OBSTACLE_RADIUS_MAX: f32 = 60.0;
pub const OBSTACLE_COLOR: Color = Color::new(0.5, 0.5, 0.5, 0.8);  // Gray
pub const OBSTACLE_REPULSION_FORCE: f32 = 1000.0;  // Force pushing cells away from obstacles

// Borders
pub const BORDER_BEHAVIOR: BorderBehavior = BorderBehavior::Wrap;  // Wrap, Bounce, or None
pub const BORDER_BOUNCE_DAMPING: f32 = 0.7;  // Velocity damping on bounce

#[derive(PartialEq, Clone, Copy)]
pub enum BorderBehavior {
    Wrap,    // Wrap to opposite side
    Bounce,  // Bounce off walls
    None,    // Pass through
}

// =============================================================================
// MEMBRANE PERMEABILITY
// =============================================================================

pub const MEMBRANE_PERMEABILITY: f32 = 0.3;  // Chance (0-1) for small particles to pass through
pub const SELECTIVE_ABSORPTION: bool = true;  // If true, only absorb beneficial particles
pub const ION_CHANNEL_COUNT: usize = 12;  // Number of ion channels in membrane
pub const ION_CHANNEL_RADIUS: f32 = 2.0;  // Visual size of ion channels
pub const ION_CHANNEL_COLOR: Color = Color::new(0.0, 1.0, 1.0, 0.6);  // Cyan

// =============================================================================
// VISUAL IMPROVEMENTS
// =============================================================================

pub const MEMBRANE_GLOW_ENABLED: bool = true;
pub const MEMBRANE_GLOW_COLOR: Color = Color::new(0.3, 0.6, 1.0, 0.2);
pub const MEMBRANE_GLOW_RADIUS: f32 = 5.0;
pub const ORGANELLE_GLOW_ENABLED: bool = true;
pub const ENERGY_INDICATOR_ENABLED: bool = true;  // Show energy bar above cell
pub const HEALTH_INDICATOR_ENABLED: bool = true;  // Show health bar above cell
