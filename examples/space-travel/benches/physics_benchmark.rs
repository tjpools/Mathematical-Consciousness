use criterion::{black_box, criterion_group, criterion_main, Criterion};
use space_travel_tribute::physics::{Vec2, CelestialBody, Spacecraft};

/// Benchmark gravitational force calculations
fn benchmark_gravity_simulation(c: &mut Criterion) {
    let sun = CelestialBody::new(
        "Sun",
        Vec2::new(0.0, 0.0),
        Vec2::zero(),
        1000.0,
        5.0,
        "yellow",
        '*',
    );
    
    let spacecraft_pos = Vec2::new(100.0, 100.0);
    let spacecraft_mass = 1.0;
    
    c.bench_function("gravitational_force", |b| {
        b.iter(|| {
            sun.gravitational_force(
                black_box(spacecraft_pos),
                black_box(spacecraft_mass)
            )
        })
    });
}

/// Benchmark full physics update for multiple bodies
fn benchmark_multi_body_physics(c: &mut Criterion) {
    let mut spacecraft = Spacecraft::new(Vec2::new(105.0, 0.0), 1000.0);
    
    let bodies = vec![
        CelestialBody::new("Sun", Vec2::new(0.0, 0.0), Vec2::zero(), 1000.0, 5.0, "yellow", '*'),
        CelestialBody::new("Earth", Vec2::new(100.0, 0.0), Vec2::new(0.0, 10.0), 10.0, 2.0, "blue", 'E'),
        CelestialBody::new("Mars", Vec2::new(150.0, 0.0), Vec2::new(0.0, 8.0), 5.0, 1.5, "red", 'M'),
    ];
    
    let dt = 0.01;
    
    c.bench_function("multi_body_gravity", |b| {
        b.iter(|| {
            spacecraft.apply_gravity(black_box(&bodies), black_box(dt));
        })
    });
}

/// Benchmark vector operations
fn benchmark_vector_math(c: &mut Criterion) {
    let v1 = Vec2::new(100.0, 200.0);
    let v2 = Vec2::new(50.0, 75.0);
    
    c.bench_function("vector_distance", |b| {
        b.iter(|| {
            black_box(v1).distance_to(black_box(&v2))
        })
    });
    
    c.bench_function("vector_normalize", |b| {
        b.iter(|| {
            black_box(v1).normalize()
        })
    });
    
    c.bench_function("vector_magnitude", |b| {
        b.iter(|| {
            black_box(v1).magnitude()
        })
    });
}

/// Benchmark spacecraft physics update
fn benchmark_spacecraft_update(c: &mut Criterion) {
    let mut spacecraft = Spacecraft::new(Vec2::new(105.0, 0.0), 1000.0);
    let dt = 0.01;
    let thrust = Vec2::new(1.0, 0.0);
    
    c.bench_function("spacecraft_thrust", |b| {
        b.iter(|| {
            spacecraft.apply_thrust(black_box(thrust), black_box(dt));
        })
    });
    
    c.bench_function("spacecraft_position_update", |b| {
        b.iter(|| {
            spacecraft.update_position(black_box(dt));
        })
    });
}

/// Historical comparison: Simulate what PDP-7 performance might have been
fn benchmark_pdp7_simulation(c: &mut Criterion) {
    // PDP-7 had ~1.75 MIPS, 8K words of memory, 18-bit architecture
    // Our simulation: What would Ken Thompson's original constraints feel like?
    
    let mut group = c.benchmark_group("historical_constraints");
    
    // Simulate limited precision (18-bit vs 64-bit)
    group.bench_function("limited_precision_physics", |b| {
        let sun = CelestialBody::new("Sun", Vec2::new(0.0, 0.0), Vec2::zero(), 1000.0, 5.0, "yellow", '*');
        let pos = Vec2::new(100.0, 100.0);
        
        b.iter(|| {
            // Simulate 18-bit precision by truncating to fewer decimal places
            let force = sun.gravitational_force(black_box(pos), black_box(1.0));
            let limited_x = (force.x * 1000.0).round() / 1000.0;
            let limited_y = (force.y * 1000.0).round() / 1000.0;
            Vec2::new(limited_x, limited_y)
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    benchmark_gravity_simulation,
    benchmark_multi_body_physics,
    benchmark_vector_math,
    benchmark_spacecraft_update,
    benchmark_pdp7_simulation
);

criterion_main!(benches);
