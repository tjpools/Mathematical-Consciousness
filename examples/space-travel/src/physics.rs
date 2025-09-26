//! Physics simulation module
//! 
//! Contains the core physics types and calculations that power
//! the Space Travel simulation engine.

use serde::{Deserialize, Serialize};

/// 2D Vector for position, velocity, acceleration
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
    
    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
    
    pub fn magnitude(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    
    pub fn normalize(&self) -> Self {
        let mag = self.magnitude();
        if mag > 0.0 {
            Self {
                x: self.x / mag,
                y: self.y / mag,
            }
        } else {
            *self
        }
    }
    
    pub fn distance_to(&self, other: &Vec2) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

impl std::ops::Add for Vec2 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl std::ops::Mul<f64> for Vec2 {
    type Output = Self;
    fn mul(self, scalar: f64) -> Self {
        Self {
            x: self.x * scalar,
            y: self.y * scalar,
        }
    }
}

/// Celestial body with mass and gravitational influence
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CelestialBody {
    pub name: String,
    pub position: Vec2,
    pub velocity: Vec2,
    pub mass: f64,
    pub radius: f64,
    pub color: String,
    pub symbol: char,
}

impl CelestialBody {
    pub fn new(name: &str, pos: Vec2, vel: Vec2, mass: f64, radius: f64, color: &str, symbol: char) -> Self {
        Self {
            name: name.to_string(),
            position: pos,
            velocity: vel,
            mass,
            radius,
            color: color.to_string(),
            symbol,
        }
    }
    
    /// Calculate gravitational force on another object
    pub fn gravitational_force(&self, other_pos: Vec2, other_mass: f64) -> Vec2 {
        const G: f64 = 6.67430e-11; // Gravitational constant (scaled for game)
        
        let direction = self.position - other_pos;
        let distance = direction.magnitude();
        
        if distance < 0.1 {
            return Vec2::zero(); // Avoid division by zero
        }
        
        let force_magnitude = (G * self.mass * other_mass) / (distance * distance);
        direction.normalize() * force_magnitude
    }
}

/// Player's spacecraft
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spacecraft {
    pub position: Vec2,
    pub velocity: Vec2,
    pub fuel: f64,
    pub thrust_power: f64,
    pub mass: f64,
    pub trail: Vec<Vec2>, // For visual effect
}

impl Spacecraft {
    pub fn new(pos: Vec2, fuel: f64) -> Self {
        Self {
            position: pos,
            velocity: Vec2::zero(),
            fuel,
            thrust_power: 100.0,
            mass: 1.0,
            trail: Vec::new(),
        }
    }
    
    /// Apply thrust in a direction
    pub fn apply_thrust(&mut self, direction: Vec2, dt: f64) {
        if self.fuel > 0.0 {
            let thrust_force = direction.normalize() * self.thrust_power;
            let acceleration = thrust_force * (1.0 / self.mass);
            self.velocity = self.velocity + acceleration * dt;
            self.fuel -= self.thrust_power * dt * 0.1; // Fuel consumption
        }
    }
    
    /// Update position based on velocity
    pub fn update_position(&mut self, dt: f64) {
        self.position = self.position + self.velocity * dt;
        
        // Add to trail for visual effect
        self.trail.push(self.position);
        if self.trail.len() > 20 {
            self.trail.remove(0);
        }
    }
    
    /// Apply gravitational forces from celestial bodies
    pub fn apply_gravity(&mut self, bodies: &[CelestialBody], dt: f64) {
        let mut total_force = Vec2::zero();
        
        for body in bodies {
            let force = body.gravitational_force(self.position, self.mass);
            total_force = total_force + force;
        }
        
        let acceleration = total_force * (1.0 / self.mass);
        self.velocity = self.velocity + acceleration * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec2_operations() {
        let v1 = Vec2::new(3.0, 4.0);
        let v2 = Vec2::new(1.0, 1.0);
        
        assert_eq!(v1.magnitude(), 5.0);
        assert_eq!(v1.distance_to(&Vec2::zero()), 5.0);
        
        let sum = v1 + v2;
        assert_eq!(sum.x, 4.0);
        assert_eq!(sum.y, 5.0);
        
        let diff = v1 - v2;
        assert_eq!(diff.x, 2.0);
        assert_eq!(diff.y, 3.0);
        
        let scaled = v1 * 2.0;
        assert_eq!(scaled.x, 6.0);
        assert_eq!(scaled.y, 8.0);
    }

    #[test]
    fn test_gravitational_force() {
        let sun = CelestialBody::new(
            "Sun", 
            Vec2::zero(), 
            Vec2::zero(), 
            1000.0, 
            5.0, 
            "yellow", 
            '*'
        );
        
        let force = sun.gravitational_force(Vec2::new(10.0, 0.0), 1.0);
        
        // Force should point toward the sun (negative x direction)
        assert!(force.x < 0.0);
        assert!(force.y.abs() < 1e-10); // Should be essentially zero
    }

    #[test]
    fn test_spacecraft_thrust() {
        let mut ship = Spacecraft::new(Vec2::zero(), 100.0);
        let initial_fuel = ship.fuel;
        
        ship.apply_thrust(Vec2::new(1.0, 0.0), 0.1);
        
        // Should have consumed fuel and gained velocity
        assert!(ship.fuel < initial_fuel);
        assert!(ship.velocity.x > 0.0);
    }
}
