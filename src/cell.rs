// Cell membrane simulation - Cell and MembraneComponent structures
// Fully integrated with growth, division, absorption, and environment interactions

use macroquad::prelude::*;
use crate::cell_constants::*;
use macroquad::rand::gen_range;

// Organelle - Mitochondrion (energy production)
#[derive(Clone)]
pub struct Mitochondrion {
    pub angle: f32,  // Angle around the center (0 to 2π)
    pub phase: f32,  // Animation phase
}

impl Mitochondrion {
    pub fn new(angle: f32) -> Self {
        Mitochondrion {
            angle,
            phase: gen_range(0.0, std::f32::consts::TAU),
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.angle += MITOCHONDRIA_ROTATION_SPEED * dt;
        self.phase += dt * 2.0;
    }

    pub fn draw(&self, center: Vec2, scale: f32) {
        let distance = MITOCHONDRIA_ORBIT_RADIUS * scale;
        let pos = center + Vec2::new(self.angle.cos(), self.angle.sin()) * distance;
        let radius = MITOCHONDRIA_RADIUS * scale;

        // Draw mitochondrion with pulsing effect
        let pulse = 0.8 + 0.2 * (self.phase.sin());
        draw_circle(pos.x, pos.y, radius * pulse, MITOCHONDRIA_COLOR);

        if ORGANELLE_GLOW_ENABLED {
            draw_circle(pos.x, pos.y, radius * pulse * 1.3, Color::new(1.0, 0.4, 0.2, 0.3));
        }
    }
}

// Organelle - Ribosome (protein synthesis)
#[derive(Clone)]
pub struct Ribosome {
    pub angle: f32,       // Angle around center
    pub orbit_radius: f32, // Distance from center
    pub phase: f32,        // Animation phase
}

impl Ribosome {
    pub fn new(angle: f32, orbit_radius: f32) -> Self {
        Ribosome {
            angle,
            orbit_radius,
            phase: gen_range(0.0, std::f32::consts::TAU),
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.angle += dt * 0.1;  // Slow drift
        self.phase += dt * 3.0;
    }

    pub fn draw(&self, center: Vec2, scale: f32) {
        let distance = self.orbit_radius * scale;
        let pos = center + Vec2::new(self.angle.cos(), self.angle.sin()) * distance;
        let radius = RIBOSOME_RADIUS * scale;

        draw_circle(pos.x, pos.y, radius, RIBOSOME_COLOR);
    }
}

// Absorbed particle being digested
#[derive(Clone)]
pub struct AbsorbedParticle {
    pub position: Vec2,          // Current position (moving toward center)
    pub energy: f32,             // Energy this particle will provide
    pub mass: f32,               // Mass this particle will provide
    pub digestion_progress: f32, // 0.0 to 1.0
}

impl AbsorbedParticle {
    pub fn new(position: Vec2, energy: f32, mass: f32) -> Self {
        AbsorbedParticle {
            position,
            energy,
            mass,
            digestion_progress: 0.0,
        }
    }

    pub fn update(&mut self, center: Vec2, dt: f32) -> bool {
        // Move toward center
        let to_center = center - self.position;
        self.position += to_center * dt * 0.5;

        // Update digestion
        self.digestion_progress += dt / PARTICLE_DIGESTION_TIME;

        // Return true if fully digested
        self.digestion_progress >= 1.0
    }

    pub fn draw(&self) {
        let alpha = 1.0 - self.digestion_progress;
        let color = Color::new(0.8, 0.8, 0.2, alpha * 0.8);
        let radius = 5.0 * (1.0 - self.digestion_progress * 0.5);
        draw_circle(self.position.x, self.position.y, radius, color);
    }
}

// Ion channel in membrane (for permeability visualization)
#[derive(Clone)]
pub struct IonChannel {
    pub circle_angle: f32,  // Position on membrane (0 to 2π)
    pub is_inner: bool,     // True if on inner membrane
}

impl IonChannel {
    pub fn new(circle_angle: f32, is_inner: bool) -> Self {
        IonChannel {
            circle_angle,
            is_inner,
        }
    }

    pub fn draw(&self, center: Vec2, scale: f32) {
        let radius = if self.is_inner {
            INNER_MEMBRANE_RADIUS * scale
        } else {
            OUTER_MEMBRANE_RADIUS * scale
        };

        let pos = center + Vec2::new(self.circle_angle.cos(), self.circle_angle.sin()) * radius;
        draw_circle(pos.x, pos.y, ION_CHANNEL_RADIUS, ION_CHANNEL_COLOR);
    }
}

// Membrane component - represents one lipid molecule in the cell membrane
pub struct MembraneComponent {
    pub position: Vec2,      // Current position of the component
    pub velocity: Vec2,      // Velocity for physics
    pub angle: f32,          // Angle the component is facing (orientation)
    pub circle_angle: f32,   // Fixed angle around the cell circle (0 to 2π)
    pub ideal_radius: f32,   // Ideal distance from center (100 for inner, 125 for outer)
    pub circle_radius: f32,  // Radius of the lipid head (circle)
    pub bar_length: f32,     // Length of the lipid tail (bar)
    pub bar_width: f32,      // Width of the lipid tail (bar)
}

impl MembraneComponent {
    pub fn new(position: Vec2, angle: f32, circle_angle: f32, ideal_radius: f32) -> Self {
        MembraneComponent {
            position,
            velocity: Vec2::ZERO,
            angle,
            circle_angle,
            ideal_radius,
            circle_radius: LIPID_CIRCLE_RADIUS,
            bar_length: LIPID_BAR_LENGTH,
            bar_width: LIPID_BAR_WIDTH,
        }
    }

    pub fn update(&mut self, dt: f32) {
        // Apply velocity
        self.position += self.velocity * dt;

        // Apply damping to velocity
        self.velocity *= DAMPING;
    }

    pub fn draw(&self) {
        let direction = Vec2::new(self.angle.cos(), self.angle.sin());

        // Draw lipid tail (bar) pointing opposite to the direction angle - hydrophobic
        let bar_start = self.position;
        let bar_end = self.position - direction * self.bar_length;
        draw_line(bar_start.x, bar_start.y, bar_end.x, bar_end.y, self.bar_width, LIPID_TAIL_COLOR);

        // Draw lipid head (circle) in the direction of the angle - hydrophilic
        let circle_pos = self.position + direction * self.circle_radius;
        draw_circle(circle_pos.x, circle_pos.y, self.circle_radius, LIPID_HEAD_COLOR);
        draw_circle_lines(circle_pos.x, circle_pos.y, self.circle_radius, LIPID_HEAD_OUTLINE_WIDTH, WHITE);
    }

    pub fn get_tail_position(&self) -> Vec2 {
        let direction = Vec2::new(self.angle.cos(), self.angle.sin());
        self.position - direction * self.bar_length
    }

    pub fn get_head_position(&self) -> Vec2 {
        let direction = Vec2::new(self.angle.cos(), self.angle.sin());
        self.position + direction * self.circle_radius
    }
}

// Cell division state
#[derive(PartialEq, Clone, Copy)]
pub enum DivisionState {
    Normal,          // Not dividing
    Preparing,       // Nucleus duplicating
    Dividing,        // Membrane pinching
    Separating(f32), // Daughter cells pushing apart (timer)
}

// Cell with membrane, organelles, and life functions
pub struct Cell {
    // Basic physics
    pub actual_center: Vec2,      // The actual center position (center of mass)
    pub center_velocity: Vec2,    // Velocity of the center
    pub head_position: Vec2,      // The head position (leads ahead during movement for pseudopod formation)
    pub head_velocity: Vec2,      // Velocity of the head
    pub input_direction: Vec2,    // Current input direction (WASD)
    pub stationary_time: f32,     // Time the head has been stationary (for delayed reforming)
    pub expansion_radius: f32,    // Invisible expanding force radius (0 = inactive)
    pub expansion_center: Vec2,   // Fixed position of the expansion zone (stays stationary when movement starts)
    pub expansion_active_time: f32, // Time the expansion has been active during movement

    // Membrane
    pub inner_membrane: Vec<MembraneComponent>,
    pub outer_membrane: Vec<MembraneComponent>,
    pub ion_channels: Vec<IonChannel>,

    // Internal organelles
    pub mitochondria: Vec<Mitochondrion>,
    pub ribosomes: Vec<Ribosome>,

    // Life stats
    pub energy: f32,              // Energy for metabolism and growth
    pub mass: f32,                // Total mass of the cell
    pub health: f32,              // Health (0-100)
    pub age: f32,                 // Age in seconds
    pub current_radius: f32,      // Current cell radius (for growth/shrink)

    // Absorption system
    pub absorbed_particles: Vec<AbsorbedParticle>,

    // Division system
    pub division_state: DivisionState,
    pub can_divide: bool,

    // ID for tracking
    pub id: usize,
    pub is_alive: bool,
}

impl Cell {
    pub fn new(center: Vec2, num_components: usize) -> Self {
        Self::new_with_id(center, num_components, 0)
    }

    pub fn new_with_id(center: Vec2, num_components: usize, id: usize) -> Self {
        let inner_membrane = Self::create_membrane_ring(center, num_components, INNER_MEMBRANE_RADIUS, true);
        let outer_membrane = Self::create_membrane_ring(center, num_components, OUTER_MEMBRANE_RADIUS, false);

        // Create mitochondria
        let mut mitochondria = Vec::new();
        for i in 0..NUM_MITOCHONDRIA {
            let angle = (i as f32 / NUM_MITOCHONDRIA as f32) * std::f32::consts::TAU;
            mitochondria.push(Mitochondrion::new(angle));
        }

        // Create ribosomes
        let mut ribosomes = Vec::new();
        for _ in 0..NUM_RIBOSOMES {
            let angle = gen_range(0.0, std::f32::consts::TAU);
            let orbit_radius = gen_range(RIBOSOME_ORBIT_RADIUS_MIN, RIBOSOME_ORBIT_RADIUS_MAX);
            ribosomes.push(Ribosome::new(angle, orbit_radius));
        }

        // Create ion channels
        let mut ion_channels = Vec::new();
        for i in 0..ION_CHANNEL_COUNT {
            let angle = (i as f32 / ION_CHANNEL_COUNT as f32) * std::f32::consts::TAU;
            let is_inner = i % 2 == 0;
            ion_channels.push(IonChannel::new(angle, is_inner));
        }

        Cell {
            // Basic physics
            actual_center: center,
            center_velocity: Vec2::ZERO,
            head_position: center,
            head_velocity: Vec2::ZERO,
            input_direction: Vec2::ZERO,
            stationary_time: 0.0,
            expansion_radius: 0.0,
            expansion_center: center,
            expansion_active_time: 0.0,

            // Membrane
            inner_membrane,
            outer_membrane,
            ion_channels,

            // Internal organelles
            mitochondria,
            ribosomes,

            // Life stats
            energy: INITIAL_CELL_ENERGY,
            mass: INITIAL_CELL_MASS,
            health: 100.0,
            age: 0.0,
            current_radius: 1.0, // Scale factor

            // Absorption system
            absorbed_particles: Vec::new(),

            // Division system
            division_state: DivisionState::Normal,
            can_divide: false,

            // ID
            id,
            is_alive: true,
        }
    }

    fn create_membrane_ring(center: Vec2, num_components: usize, radius: f32, inward_facing: bool) -> Vec<MembraneComponent> {
        const TWO_PI: f32 = 2.0 * std::f32::consts::PI;

        (0..num_components)
            .map(|i| {
                let circle_angle = (i as f32 / num_components as f32) * TWO_PI;
                let position = center + Vec2::new(radius * circle_angle.cos(), radius * circle_angle.sin());

                // Inner membrane faces inward (heads toward center), outer faces outward
                let orientation_angle = if inward_facing {
                    circle_angle + std::f32::consts::PI
                } else {
                    circle_angle
                };

                MembraneComponent::new(position, orientation_angle, circle_angle, radius)
            })
            .collect()
    }

    fn update_head_physics(&mut self, dt: f32) {
        if self.input_direction.length() > 0.0 {
            let acceleration = self.input_direction.normalize() * HEAD_ACCELERATION;
            self.head_velocity += acceleration * dt;
        }

        // Clamp to maximum speed
        if self.head_velocity.length() > HEAD_MAX_SPEED {
            self.head_velocity = self.head_velocity.normalize() * HEAD_MAX_SPEED;
        }

        self.head_velocity *= HEAD_DAMPING;
        self.head_position += self.head_velocity * dt;
    }

    fn update_center_physics(&mut self, dt: f32) {
        let to_head = self.head_position - self.actual_center;
        self.center_velocity += to_head * CENTER_FOLLOW_STRENGTH * dt;

        // Clamp to maximum speed
        if self.center_velocity.length() > CENTER_MAX_SPEED {
            self.center_velocity = self.center_velocity.normalize() * CENTER_MAX_SPEED;
        }

        self.center_velocity *= CENTER_DAMPING;
        self.actual_center += self.center_velocity * dt;
    }

    fn update_expansion_state(&mut self, dt: f32) {
        if self.head_velocity.length() < HEAD_STATIONARY_THRESHOLD {
            // Cell is stationary - grow expansion zone
            self.stationary_time += dt;
            self.expansion_active_time = 0.0; // Reset movement timer

            if self.stationary_time > STATIONARY_DELAY {
                if self.expansion_radius == 0.0 {
                    // Expansion just started - set its fixed center position
                    self.expansion_radius = EXPANSION_INITIAL_RADIUS;
                    self.expansion_center = self.actual_center;
                } else if self.expansion_radius < OUTER_MEMBRANE_RADIUS {
                    self.expansion_radius += EXPANSION_GROWTH_RATE * dt;
                    self.expansion_center = self.actual_center; // Update center while stationary
                } else {
                    self.expansion_radius = OUTER_MEMBRANE_RADIUS;
                    self.expansion_center = self.actual_center; // Update center while stationary
                }
            }
        } else {
            // Cell is moving - keep expansion active for a duration, but stationary
            self.stationary_time = 0.0;

            if self.expansion_radius > 0.0 {
                self.expansion_active_time += dt;

                // Deactivate expansion after persist time
                if self.expansion_active_time >= EXPANSION_PERSIST_TIME {
                    self.expansion_radius = 0.0;
                    self.expansion_active_time = 0.0;
                }
                // Otherwise keep expansion_radius and expansion_center unchanged (stationary)
            }
        }
    }

    pub fn update(&mut self, dt: f32) {
        // Update age
        self.age += dt;

        // Metabolism - consume energy
        self.energy -= METABOLISM_RATE * dt * self.current_radius;

        // Die if out of energy
        if self.energy <= 0.0 {
            self.health -= 10.0 * dt;
            if self.health <= 0.0 {
                self.is_alive = false;
                return;
            }
        }

        // Update organelles
        for mito in &mut self.mitochondria {
            mito.update(dt);
        }
        for ribo in &mut self.ribosomes {
            ribo.update(dt);
        }

        // Update absorbed particles (digestion)
        let mut digested_energy = 0.0;
        let mut digested_mass = 0.0;
        self.absorbed_particles.retain_mut(|particle| {
            let is_digested = particle.update(self.actual_center, dt);
            if is_digested {
                digested_energy += particle.energy;
                digested_mass += particle.mass;
            }
            !is_digested
        });

        // Gain energy and mass from digestion
        self.energy += digested_energy;
        self.mass += digested_mass;

        // Growth mechanics
        self.update_growth(dt);

        // Check division conditions
        self.can_divide = self.current_radius * INNER_MEMBRANE_RADIUS >= DIVISION_SIZE_THRESHOLD
                          && self.energy >= DIVISION_ENERGY_THRESHOLD
                          && self.division_state == DivisionState::Normal;

        // Update physics
        self.update_head_physics(dt);
        self.update_center_physics(dt);
        self.update_expansion_state(dt);

        // Apply forces to membrane
        let scale = self.current_radius;
        Self::apply_head_push_forces(&mut self.inner_membrane, self.head_position, dt, scale);
        Self::apply_head_push_forces(&mut self.outer_membrane, self.head_position, dt, scale);

        if self.expansion_radius > 0.0 {
            Self::apply_expansion_forces(&mut self.inner_membrane, self.expansion_center, self.expansion_radius, dt);
            Self::apply_expansion_forces(&mut self.outer_membrane, self.expansion_center, self.expansion_radius, dt);
        }

        // Keep membrane layers separated by at least the lipid tail length
        Self::apply_membrane_separation_forces(&mut self.inner_membrane, &mut self.outer_membrane, dt);

        // Update membrane components
        let movement_direction = if self.head_velocity.length() > MOVEMENT_DIRECTION_THRESHOLD {
            self.head_velocity.normalize()
        } else {
            Vec2::ZERO
        };

        let inner_distance = INNER_DESIRED_NEIGHBOR_DISTANCE * scale;
        let outer_distance = OUTER_DESIRED_NEIGHBOR_DISTANCE * scale;

        Self::update_membrane_ring(&mut self.inner_membrane, self.actual_center, self.head_position, movement_direction, inner_distance, dt);
        Self::update_membrane_ring(&mut self.outer_membrane, self.actual_center, self.head_position, movement_direction, outer_distance, dt);
    }

    fn update_growth(&mut self, dt: f32) {
        // Target radius based on mass
        let target_radius = (self.mass / INITIAL_CELL_MASS).sqrt();
        let target_radius = target_radius.min(MAX_CELL_RADIUS / INNER_MEMBRANE_RADIUS);

        // Grow or shrink toward target
        if self.current_radius < target_radius && self.energy > GROWTH_ENERGY_COST * dt {
            let growth = GROWTH_RATE * dt / INNER_MEMBRANE_RADIUS;
            self.current_radius += growth;
            self.energy -= GROWTH_ENERGY_COST * dt;
        } else if self.current_radius > target_radius {
            // Shrink if too big for mass
            let shrink = GROWTH_RATE * dt / INNER_MEMBRANE_RADIUS * 0.5;
            self.current_radius -= shrink;
            self.current_radius = self.current_radius.max(0.5);
        }

        // Clamp radius
        self.current_radius = self.current_radius.clamp(0.5, MAX_CELL_RADIUS / INNER_MEMBRANE_RADIUS);
    }

    // Absorb a particle (called externally by CellManager)
    pub fn absorb_particle(&mut self, position: Vec2, energy: f32, mass: f32) {
        self.absorbed_particles.push(AbsorbedParticle::new(position, energy, mass));
    }

    // Check if point is inside cell membrane
    pub fn contains_point(&self, point: Vec2) -> bool {
        let distance = (point - self.actual_center).length();
        distance < OUTER_MEMBRANE_RADIUS * self.current_radius
    }

    // Get outer radius
    pub fn get_outer_radius(&self) -> f32 {
        OUTER_MEMBRANE_RADIUS * self.current_radius
    }

    // Get inner radius
    pub fn get_inner_radius(&self) -> f32 {
        INNER_MEMBRANE_RADIUS * self.current_radius
    }

    // Initiate cell division - returns new daughter cell
    pub fn try_divide(&mut self) -> Option<Cell> {
        if !self.can_divide {
            return None;
        }

        // Consume energy for division
        self.energy -= DIVISION_ENERGY_COST;

        // Split mass and energy
        self.mass *= 0.5;
        self.energy *= 0.5;

        // Reset size
        self.current_radius = 1.0;

        // Create daughter cell offset from this one
        let offset = Vec2::new(50.0, 0.0);
        let daughter_center = self.actual_center + offset;

        let mut daughter = Cell::new_with_id(daughter_center, self.inner_membrane.len(), self.id + 1);
        daughter.mass = self.mass;
        daughter.energy = self.energy;
        daughter.current_radius = 1.0;

        // Give both cells separation velocity
        let separation_dir = offset.normalize();
        self.center_velocity -= separation_dir * 50.0;
        daughter.center_velocity = separation_dir * 50.0;

        self.division_state = DivisionState::Separating(DIVISION_SEPARATION_TIME);
        daughter.division_state = DivisionState::Separating(DIVISION_SEPARATION_TIME);

        Some(daughter)
    }

    fn apply_head_push_forces(membrane: &mut Vec<MembraneComponent>, head_center: Vec2, dt: f32, scale: f32) {
        for component in membrane.iter_mut() {
            let to_component = component.position - head_center;
            let distance = to_component.length();
            let scaled_head_radius = HEAD_RADIUS * scale;

            if distance > 0.0 && distance < scaled_head_radius {
                let push_direction = to_component / distance;
                let penetration = scaled_head_radius - distance;
                component.velocity += push_direction * penetration * HEAD_PUSH_FORCE * dt;
            }
        }
    }

    fn apply_expansion_forces(membrane: &mut Vec<MembraneComponent>, center: Vec2, expansion_radius: f32, dt: f32) {
        for component in membrane.iter_mut() {
            let to_component = component.position - center;
            let distance = to_component.length();

            if distance > 0.0 && distance < expansion_radius {
                let push_direction = to_component / distance;
                let penetration = expansion_radius - distance;
                component.velocity += push_direction * penetration * EXPANSION_PUSH_FORCE * dt;
            }
        }
    }

    fn apply_membrane_separation_forces(inner_membrane: &mut Vec<MembraneComponent>, outer_membrane: &mut Vec<MembraneComponent>, dt: f32) {
        let min_distance = LIPID_BAR_LENGTH;

        // Calculate approximate center based on inner membrane average position
        let center = {
            let sum: Vec2 = inner_membrane.iter().map(|c| c.position).fold(Vec2::ZERO, |acc, p| acc + p);
            sum / inner_membrane.len() as f32
        };

        // Check each corresponding pair of inner/outer components
        for i in 0..inner_membrane.len() {
            let inner_pos = inner_membrane[i].position;
            let outer_pos = outer_membrane[i].position;

            // === Radial separation force ===
            let delta = outer_pos - inner_pos;
            let distance = delta.length();

            if distance > 0.0 && distance < min_distance {
                // Membranes are too close - apply repulsion forces
                let separation_direction = delta / distance;
                let penetration = min_distance - distance;
                let force_magnitude = penetration * MEMBRANE_SEPARATION_FORCE * dt;

                // Push inner membrane inward, outer membrane outward
                inner_membrane[i].velocity -= separation_direction * force_magnitude;
                outer_membrane[i].velocity += separation_direction * force_magnitude;
            }

            // === Angular alignment force ===
            // Keep paired components at the same angle from center
            let inner_from_center = inner_pos - center;
            let outer_from_center = outer_pos - center;

            let inner_angle = inner_from_center.y.atan2(inner_from_center.x);
            let inner_radius = inner_from_center.length();
            let outer_radius = outer_from_center.length();

            if inner_radius > 0.0 && outer_radius > 0.0 {
                // Calculate where the outer component SHOULD be (same angle as inner, but at outer radius)
                let ideal_outer_pos = center + Vec2::new(inner_angle.cos(), inner_angle.sin()) * outer_radius;

                // Apply force to pull outer component toward ideal angular position
                let alignment_delta = ideal_outer_pos - outer_pos;
                let alignment_force = alignment_delta * MEMBRANE_ALIGNMENT_FORCE * dt;
                outer_membrane[i].velocity += alignment_force;

                // Apply opposite force to inner component to conserve momentum
                inner_membrane[i].velocity -= alignment_force * 0.3; // Weaker counter-force
            }
        }
    }

    fn update_membrane_ring(membrane: &mut Vec<MembraneComponent>, actual_center: Vec2, head_position: Vec2, movement_direction: Vec2, desired_distance: f32, dt: f32) {
        // Update component physics
        for component in membrane.iter_mut() {
            Self::update_component_physics(component, actual_center, head_position, movement_direction, dt);
        }

        // Apply neighbor interaction forces for elastic behavior
        let neighbor_forces = Self::calculate_neighbor_forces(membrane, desired_distance);
        for (component, force) in membrane.iter_mut().zip(neighbor_forces.iter()) {
            component.velocity += *force * dt;
        }
    }

    fn calculate_neighbor_forces(membrane: &[MembraneComponent], desired_distance: f32) -> Vec<Vec2> {
        let num_components = membrane.len();
        let mut forces = vec![Vec2::ZERO; num_components];

        for i in 0..num_components {
            let current_pos = membrane[i].position;
            let prev_idx = if i == 0 { num_components - 1 } else { i - 1 };
            let next_idx = if i == num_components - 1 { 0 } else { i + 1 };

            forces[i] += Self::calculate_spring_force(current_pos, membrane[prev_idx].position, desired_distance);
            forces[i] += Self::calculate_spring_force(current_pos, membrane[next_idx].position, desired_distance);
        }

        forces
    }

    fn calculate_spring_force(from: Vec2, to: Vec2, desired_distance: f32) -> Vec2 {
        let delta = to - from;
        let distance = delta.length();

        if distance > 0.0 {
            let displacement = distance - desired_distance;
            (delta / distance) * displacement * NEIGHBOR_FORCE_STRENGTH
        } else {
            Vec2::ZERO
        }
    }

    fn update_component_physics(component: &mut MembraneComponent, actual_center: Vec2, head_position: Vec2, movement_direction: Vec2, dt: f32) {
        // Apply membrane surface flow and forward migration during movement
        if movement_direction.length() > MOVEMENT_DIRECTION_THRESHOLD {
            Self::apply_membrane_flow(component, movement_direction, dt);
            Self::apply_forward_migration(component, head_position, movement_direction, dt);
        }

        // Update component orientation to point toward/away from actual center
        let to_center = actual_center - component.position;
        let angle_to_center = to_center.y.atan2(to_center.x);

        // Inner membrane: heads toward center, tails outward
        // Outer membrane: heads outward, tails toward center
        if component.ideal_radius == INNER_MEMBRANE_RADIUS {
            component.angle = angle_to_center; // Heads point toward center
        } else {
            component.angle = angle_to_center + std::f32::consts::PI; // Heads point away from center
        }

        // Update position
        component.update(dt);
    }

    fn apply_membrane_flow(component: &mut MembraneComponent, movement_direction: Vec2, dt: f32) {
        let component_dir = Vec2::new(component.circle_angle.cos(), component.circle_angle.sin());
        let tangent = Vec2::new(-component_dir.y, component_dir.x);

        let flow_alignment = tangent.dot(movement_direction);
        let flow_rate = flow_alignment * MEMBRANE_FLOW_SPEED;

        component.circle_angle += flow_rate * dt;

        // Normalize angle to 0-2π range
        const TWO_PI: f32 = 2.0 * std::f32::consts::PI;
        if component.circle_angle > TWO_PI {
            component.circle_angle -= TWO_PI;
        } else if component.circle_angle < 0.0 {
            component.circle_angle += TWO_PI;
        }
    }

    fn apply_forward_migration(component: &mut MembraneComponent, head_position: Vec2, movement_direction: Vec2, dt: f32) {
        let to_component = component.position - head_position;
        let distance_behind = -to_component.dot(movement_direction);

        if distance_behind > 0.0 {
            let flow_factor = (distance_behind / FLOW_DISTANCE_NORMALIZER).min(MAX_FLOW_FACTOR);
            component.velocity += movement_direction * flow_factor * MEMBRANE_FORWARD_FLOW_STRENGTH * dt;
        }
    }

    pub fn handle_movement(&mut self) {
        // WASD input
        let mut input = Vec2::ZERO;

        if is_key_down(KeyCode::W) {
            input.y -= 1.0;
        }
        if is_key_down(KeyCode::S) {
            input.y += 1.0;
        }
        if is_key_down(KeyCode::A) {
            input.x -= 1.0;
        }
        if is_key_down(KeyCode::D) {
            input.x += 1.0;
        }

        // Store input direction for physics update
        self.input_direction = input;
    }

    pub fn draw(&self) {
        let scale = self.current_radius;

        // Draw expansion zone if active (blue circle stays stationary)
        if self.expansion_radius > 0.0 {
            draw_circle(self.expansion_center.x, self.expansion_center.y, self.expansion_radius, EXPANSION_ZONE_COLOR);
            draw_circle_lines(self.expansion_center.x, self.expansion_center.y, self.expansion_radius, EXPANSION_ZONE_BORDER_WIDTH, EXPANSION_ZONE_BORDER_COLOR);
        }

        // Draw membrane glow
        if MEMBRANE_GLOW_ENABLED {
            let glow_radius = (OUTER_MEMBRANE_RADIUS + MEMBRANE_GLOW_RADIUS) * scale;
            draw_circle(self.actual_center.x, self.actual_center.y, glow_radius, MEMBRANE_GLOW_COLOR);
        }

        // Draw cytoplasm background
        let inner_radius = INNER_MEMBRANE_RADIUS * scale;
        draw_circle(self.actual_center.x, self.actual_center.y, inner_radius, Color::new(0.1, 0.1, 0.15, 0.6));

        // Draw nucleus
        let nucleus_radius = NUCLEUS_RADIUS * scale;
        draw_circle(self.actual_center.x, self.actual_center.y, nucleus_radius, NUCLEUS_COLOR);
        draw_circle_lines(self.actual_center.x, self.actual_center.y, nucleus_radius, NUCLEUS_BORDER_WIDTH, NUCLEUS_BORDER_COLOR);

        // Draw mitochondria
        for mito in &self.mitochondria {
            mito.draw(self.actual_center, scale);
        }

        // Draw ribosomes
        for ribo in &self.ribosomes {
            ribo.draw(self.actual_center, scale);
        }

        // Draw absorbed particles being digested
        for particle in &self.absorbed_particles {
            particle.draw();
        }

        // Draw membrane components
        for component in &self.inner_membrane {
            component.draw();
        }
        for component in &self.outer_membrane {
            component.draw();
        }

        // Draw ion channels
        for channel in &self.ion_channels {
            channel.draw(self.actual_center, scale);
        }

        // Draw head zone
        let head_radius = HEAD_RADIUS * scale;
        draw_circle(self.head_position.x, self.head_position.y, head_radius, HEAD_ZONE_COLOR);
        draw_circle_lines(self.head_position.x, self.head_position.y, head_radius, HEAD_ZONE_BORDER_WIDTH, HEAD_ZONE_BORDER_COLOR);

        // Draw center markers for reference
        draw_circle(self.actual_center.x, self.actual_center.y, CENTER_MARKER_RADIUS, GREEN);
        draw_circle(self.head_position.x, self.head_position.y, CENTER_MARKER_RADIUS, RED);

        // Draw health and energy bars
        if HEALTH_INDICATOR_ENABLED || ENERGY_INDICATOR_ENABLED {
            self.draw_status_bars();
        }

        // Draw division indicator
        if self.can_divide {
            let indicator_pos = self.actual_center - Vec2::new(0.0, OUTER_MEMBRANE_RADIUS * scale + 30.0);
            draw_text("READY TO DIVIDE", indicator_pos.x - 50.0, indicator_pos.y, 16.0, YELLOW);
        }
    }

    fn draw_status_bars(&self) {
        let bar_y_offset = -OUTER_MEMBRANE_RADIUS * self.current_radius - 50.0;
        let bar_width = 100.0;
        let bar_height = 8.0;
        let bar_x = self.actual_center.x - bar_width / 2.0;

        // Energy bar
        if ENERGY_INDICATOR_ENABLED {
            let energy_y = self.actual_center.y + bar_y_offset;
            let energy_percent = (self.energy / (DIVISION_ENERGY_THRESHOLD * 1.2)).min(1.0);

            // Background
            draw_rectangle(bar_x, energy_y, bar_width, bar_height, Color::new(0.2, 0.2, 0.2, 0.8));

            // Energy fill
            let energy_color = if self.energy > DIVISION_ENERGY_THRESHOLD {
                Color::new(0.0, 1.0, 0.8, 0.9)
            } else {
                Color::new(1.0, 0.8, 0.0, 0.9)
            };
            draw_rectangle(bar_x, energy_y, bar_width * energy_percent, bar_height, energy_color);

            // Border
            draw_rectangle_lines(bar_x, energy_y, bar_width, bar_height, 1.0, WHITE);

            // Label
            draw_text("Energy", bar_x, energy_y - 2.0, 14.0, WHITE);
        }

        // Health bar
        if HEALTH_INDICATOR_ENABLED {
            let health_y = self.actual_center.y + bar_y_offset + 15.0;
            let health_percent = (self.health / 100.0).min(1.0);

            // Background
            draw_rectangle(bar_x, health_y, bar_width, bar_height, Color::new(0.2, 0.2, 0.2, 0.8));

            // Health fill
            let health_color = if self.health > 70.0 {
                Color::new(0.0, 1.0, 0.0, 0.9)
            } else if self.health > 30.0 {
                Color::new(1.0, 1.0, 0.0, 0.9)
            } else {
                Color::new(1.0, 0.0, 0.0, 0.9)
            };
            draw_rectangle(bar_x, health_y, bar_width * health_percent, bar_height, health_color);

            // Border
            draw_rectangle_lines(bar_x, health_y, bar_width, bar_height, 1.0, WHITE);

            // Label
            draw_text("Health", bar_x, health_y - 2.0, 14.0, WHITE);
        }
    }
}
