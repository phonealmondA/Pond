// Cell Manager - Manages multiple cells, physics integration, and environment
// Handles cell spawning, division, death, absorption, and environmental interactions

use macroquad::prelude::*;
use crate::cell::*;
use crate::cell_constants::*;
use crate::proton::Proton;
use crate::proton_manager::ProtonManager;
use crate::atom::{PathFollowingAtom, AtomManager};
use crate::ring::{Ring, RingManager};
use macroquad::rand::gen_range;

// Environment obstacle
pub struct Obstacle {
    pub position: Vec2,
    pub radius: f32,
}

impl Obstacle {
    pub fn new(position: Vec2, radius: f32) -> Self {
        Obstacle { position, radius }
    }

    pub fn draw(&self) {
        draw_circle(self.position.x, self.position.y, self.radius, OBSTACLE_COLOR);
        draw_circle_lines(self.position.x, self.position.y, self.radius, 2.0, Color::new(0.3, 0.3, 0.3, 1.0));
    }
}

// Chemical gradient visualization point
pub struct GradientParticle {
    pub position: Vec2,
    pub phase: f32,
}

pub struct CellManager {
    pub cells: Vec<Cell>,
    pub obstacles: Vec<Obstacle>,
    pub gradient_particles: Vec<GradientParticle>,
    next_cell_id: usize,
    pub player_controlled_cell: Option<usize>, // Index of player-controlled cell
}

impl CellManager {
    pub fn new() -> Self {
        CellManager {
            cells: Vec::new(),
            obstacles: Vec::new(),
            gradient_particles: Vec::new(),
            next_cell_id: 0,
            player_controlled_cell: None,
        }
    }

    pub fn spawn_cell(&mut self, position: Vec2, num_components: usize) -> usize {
        let id = self.next_cell_id;
        self.next_cell_id += 1;

        let cell = Cell::new_with_id(position, num_components, id);
        self.cells.push(cell);

        id
    }

    pub fn spawn_obstacles(&mut self, screen_width: f32, screen_height: f32) {
        self.obstacles.clear();

        for _ in 0..NUM_OBSTACLES {
            let x = gen_range(100.0, screen_width - 100.0);
            let y = gen_range(100.0, screen_height - 100.0);
            let radius = gen_range(OBSTACLE_RADIUS_MIN, OBSTACLE_RADIUS_MAX);

            self.obstacles.push(Obstacle::new(Vec2::new(x, y), radius));
        }
    }

    pub fn create_gradient_visualization(&mut self) {
        self.gradient_particles.clear();

        if !GRADIENT_ENABLED {
            return;
        }

        // Create visual particles showing gradient
        let center = Vec2::new(GRADIENT_CENTER.0, GRADIENT_CENTER.1);
        let num_rings = 10;

        for ring_idx in 1..=num_rings {
            let radius = (ring_idx as f32 / num_rings as f32) * GRADIENT_MAX_DISTANCE;
            let num_particles = ring_idx * 12;

            for i in 0..num_particles {
                let angle = (i as f32 / num_particles as f32) * std::f32::consts::TAU;
                let position = center + Vec2::new(angle.cos(), angle.sin()) * radius;
                let phase = gen_range(0.0, std::f32::consts::TAU);

                self.gradient_particles.push(GradientParticle { position, phase });
            }
        }
    }

    pub fn update(&mut self, dt: f32, screen_width: f32, screen_height: f32) {
        // Update all cells
        for cell in &mut self.cells {
            cell.update(dt);
        }

        // Apply environmental forces
        self.apply_gradient_forces(dt);
        self.apply_obstacle_forces(dt);
        self.apply_border_behavior(screen_width, screen_height);

        // Handle cell-cell interactions
        self.handle_cell_collisions(dt);

        // Handle division
        self.handle_cell_divisions();

        // Remove dead cells
        self.cells.retain(|cell| cell.is_alive);

        // Update gradient visualization
        for particle in &mut self.gradient_particles {
            particle.phase += dt * 2.0;
        }
    }

    fn apply_gradient_forces(&mut self, dt: f32) {
        if !GRADIENT_ENABLED {
            return;
        }

        let gradient_center = Vec2::new(GRADIENT_CENTER.0, GRADIENT_CENTER.1);

        for cell in &mut self.cells {
            let to_center = gradient_center - cell.actual_center;
            let distance = to_center.length();

            if distance > 0.0 && distance < GRADIENT_MAX_DISTANCE {
                let strength_factor = 1.0 - (distance / GRADIENT_MAX_DISTANCE);
                let force = to_center.normalize() * GRADIENT_STRENGTH * strength_factor * dt;
                cell.center_velocity += force;
                cell.head_velocity += force * 0.5;
            }
        }
    }

    fn apply_obstacle_forces(&mut self, dt: f32) {
        for cell in &mut self.cells {
            for obstacle in &self.obstacles {
                let to_cell = cell.actual_center - obstacle.position;
                let distance = to_cell.length();
                let total_radius = obstacle.radius + cell.get_outer_radius();

                if distance > 0.0 && distance < total_radius {
                    let penetration = total_radius - distance;
                    let repulsion = to_cell.normalize() * penetration * OBSTACLE_REPULSION_FORCE * dt;

                    cell.center_velocity += repulsion;
                    cell.head_velocity += repulsion;

                    // Also push membrane directly
                    for component in &mut cell.inner_membrane {
                        let to_component = component.position - obstacle.position;
                        let comp_dist = to_component.length();
                        if comp_dist > 0.0 && comp_dist < obstacle.radius + 50.0 {
                            let comp_penetration = obstacle.radius + 50.0 - comp_dist;
                            component.velocity += to_component.normalize() * comp_penetration * 100.0 * dt;
                        }
                    }
                    for component in &mut cell.outer_membrane {
                        let to_component = component.position - obstacle.position;
                        let comp_dist = to_component.length();
                        if comp_dist > 0.0 && comp_dist < obstacle.radius + 50.0 {
                            let comp_penetration = obstacle.radius + 50.0 - comp_dist;
                            component.velocity += to_component.normalize() * comp_penetration * 100.0 * dt;
                        }
                    }
                }
            }
        }
    }

    fn apply_border_behavior(&mut self, screen_width: f32, screen_height: f32) {
        for cell in &mut self.cells {
            match BORDER_BEHAVIOR {
                BorderBehavior::Wrap => {
                    // Wrap to opposite side
                    if cell.actual_center.x < 0.0 {
                        cell.actual_center.x += screen_width;
                        cell.head_position.x += screen_width;
                        for comp in &mut cell.inner_membrane {
                            comp.position.x += screen_width;
                        }
                        for comp in &mut cell.outer_membrane {
                            comp.position.x += screen_width;
                        }
                    } else if cell.actual_center.x > screen_width {
                        cell.actual_center.x -= screen_width;
                        cell.head_position.x -= screen_width;
                        for comp in &mut cell.inner_membrane {
                            comp.position.x -= screen_width;
                        }
                        for comp in &mut cell.outer_membrane {
                            comp.position.x -= screen_width;
                        }
                    }

                    if cell.actual_center.y < 0.0 {
                        cell.actual_center.y += screen_height;
                        cell.head_position.y += screen_height;
                        for comp in &mut cell.inner_membrane {
                            comp.position.y += screen_height;
                        }
                        for comp in &mut cell.outer_membrane {
                            comp.position.y += screen_height;
                        }
                    } else if cell.actual_center.y > screen_height {
                        cell.actual_center.y -= screen_height;
                        cell.head_position.y -= screen_height;
                        for comp in &mut cell.inner_membrane {
                            comp.position.y -= screen_height;
                        }
                        for comp in &mut cell.outer_membrane {
                            comp.position.y -= screen_height;
                        }
                    }
                }
                BorderBehavior::Bounce => {
                    let radius = cell.get_outer_radius();

                    if cell.actual_center.x - radius < 0.0 || cell.actual_center.x + radius > screen_width {
                        cell.center_velocity.x *= -BORDER_BOUNCE_DAMPING;
                        cell.head_velocity.x *= -BORDER_BOUNCE_DAMPING;
                        if cell.actual_center.x - radius < 0.0 {
                            cell.actual_center.x = radius;
                        } else {
                            cell.actual_center.x = screen_width - radius;
                        }
                    }

                    if cell.actual_center.y - radius < 0.0 || cell.actual_center.y + radius > screen_height {
                        cell.center_velocity.y *= -BORDER_BOUNCE_DAMPING;
                        cell.head_velocity.y *= -BORDER_BOUNCE_DAMPING;
                        if cell.actual_center.y - radius < 0.0 {
                            cell.actual_center.y = radius;
                        } else {
                            cell.actual_center.y = screen_height - radius;
                        }
                    }
                }
                BorderBehavior::None => {
                    // Do nothing
                }
            }
        }
    }

    fn handle_cell_collisions(&mut self, dt: f32) {
        let num_cells = self.cells.len();
        if num_cells < 2 {
            return;
        }

        // Simple collision resolution between cells
        for i in 0..(num_cells - 1) {
            for j in (i + 1)..num_cells {
                let (left, right) = self.cells.split_at_mut(j);
                let cell_a = &mut left[i];
                let cell_b = &mut right[0];

                let delta = cell_b.actual_center - cell_a.actual_center;
                let distance = delta.length();
                let total_radius = cell_a.get_outer_radius() + cell_b.get_outer_radius();

                if distance > 0.0 && distance < total_radius {
                    let penetration = total_radius - distance;
                    let separation = delta.normalize() * penetration * 0.5;

                    cell_a.center_velocity -= separation * 10.0 * dt;
                    cell_b.center_velocity += separation * 10.0 * dt;
                }
            }
        }
    }

    fn handle_cell_divisions(&mut self) {
        let mut new_cells = Vec::new();

        for cell in &mut self.cells {
            if let Some(daughter) = cell.try_divide() {
                new_cells.push(daughter);
            }
        }

        self.cells.extend(new_cells);
    }

    // Physics integration - check protons for absorption
    pub fn integrate_with_protons(&mut self, proton_manager: &mut ProtonManager, dt: f32) {
        // This would need access to protons through proton_manager
        // For now, we'll skip direct proton absorption
        // The alternative is to add a method to ProtonManager for this
    }

    // Physics integration - rings affect cells
    pub fn integrate_with_rings(&mut self, ring_manager: &RingManager, dt: f32) {
        let rings = ring_manager.get_all_rings();
        for cell in &mut self.cells {
            for ring in rings {
                // Check if ring intersects with cell membrane
                let ring_center = ring.get_center();
                let ring_radius = ring.get_radius();
                let distance_to_center = (ring_center - cell.actual_center).length();

                // If ring passes through membrane
                if (distance_to_center - ring_radius).abs() < cell.get_outer_radius() {
                    // Apply force pushing membrane outward
                    for component in &mut cell.outer_membrane {
                        let to_component = component.position - ring_center;
                        let comp_distance = to_component.length();

                        if (comp_distance - ring_radius).abs() < 10.0 {
                            let push = to_component.normalize() * CELL_RING_PUSH_FORCE * dt;
                            component.velocity += push;
                        }
                    }

                    // Cell takes damage and absorbs some energy
                    cell.health -= RING_DAMAGE_PER_HIT * dt;
                    cell.energy += RING_ENERGY_ABSORPTION * dt;
                }
            }
        }
    }

    // Physics integration - atoms can be absorbed
    pub fn integrate_with_atoms(&mut self, atom_manager: &mut AtomManager) {
        // This would need access to atoms through atom_manager
        // For now, we'll skip direct atom absorption
    }

    pub fn handle_player_input(&mut self) {
        if let Some(idx) = self.player_controlled_cell {
            if idx < self.cells.len() {
                self.cells[idx].handle_movement();

                // Press SPACE to divide
                if is_key_pressed(KeyCode::Space) && self.cells[idx].can_divide {
                    self.cells[idx].try_divide();
                }
            }
        }
    }

    pub fn draw(&self) {
        // Draw gradient visualization
        if GRADIENT_ENABLED {
            for particle in &self.gradient_particles {
                let alpha = 0.3 + 0.2 * particle.phase.sin();
                let color = Color::new(0.0, 1.0, 0.5, alpha * 0.3);
                draw_circle(particle.position.x, particle.position.y, 3.0, color);
            }

            // Draw gradient center
            let center = Vec2::new(GRADIENT_CENTER.0, GRADIENT_CENTER.1);
            draw_circle(center.x, center.y, 20.0, Color::new(0.0, 1.0, 0.5, 0.3));
            draw_circle_lines(center.x, center.y, 20.0, 2.0, Color::new(0.0, 1.0, 0.5, 0.8));
            draw_text("NUTRIENT", center.x - 30.0, center.y - 30.0, 16.0, GREEN);
        }

        // Draw obstacles
        for obstacle in &self.obstacles {
            obstacle.draw();
        }

        // Draw all cells
        for cell in &self.cells {
            cell.draw();
        }

        // Draw stats
        self.draw_stats();
    }

    fn draw_stats(&self) {
        let y_start = 100.0;
        let line_height = 20.0;

        draw_text(
            &format!("Cells: {}", self.cells.len()),
            10.0,
            y_start,
            20.0,
            WHITE,
        );

        if let Some(idx) = self.player_controlled_cell {
            if idx < self.cells.len() {
                let cell = &self.cells[idx];
                draw_text(
                    &format!("Energy: {:.0}", cell.energy),
                    10.0,
                    y_start + line_height,
                    20.0,
                    YELLOW,
                );
                draw_text(
                    &format!("Mass: {:.0}", cell.mass),
                    10.0,
                    y_start + line_height * 2.0,
                    20.0,
                    YELLOW,
                );
                draw_text(
                    &format!("Age: {:.1}s", cell.age),
                    10.0,
                    y_start + line_height * 3.0,
                    20.0,
                    YELLOW,
                );
            }
        }
    }
}
