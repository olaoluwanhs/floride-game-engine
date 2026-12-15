use game_types::{EntityId, Vec3};
use physics_api::{
    DynamicBodyDesc, PhysicsTransform, PhysicsWorld, PrimitiveShape, Quaternion, RayQuery,
    SphericalJointDesc, StaticColliderDesc,
};
use physics_rapier::RapierWorld;

#[test]
fn spherical_joint_keeps_two_dynamic_bodies_attached_under_gravity() {
    let mut world = RapierWorld::new();
    world
        .create_static_collider(&StaticColliderDesc {
            entity_id: None,
            transform: PhysicsTransform::IDENTITY,
            shape: PrimitiveShape::Plane { half_extents: None },
        })
        .expect("floor collider should build");

    let upper = world
        .create_dynamic_body(&DynamicBodyDesc {
            entity_id: EntityId::new(1),
            transform: PhysicsTransform::new(Vec3::new(0.0, 2.0, 0.0), Quaternion::IDENTITY),
            shape: PrimitiveShape::Capsule {
                radius: 0.1,
                half_height: 0.2,
            },
            mass_kg: 5.0,
            friction: 0.7,
            elasticity: 0.05,
        })
        .expect("upper body should build");

    let lower = world
        .create_dynamic_body(&DynamicBodyDesc {
            entity_id: EntityId::new(2),
            transform: PhysicsTransform::new(Vec3::new(0.0, 1.4, 0.0), Quaternion::IDENTITY),
            shape: PrimitiveShape::Capsule {
                radius: 0.1,
                half_height: 0.2,
            },
            mass_kg: 3.0,
            friction: 0.7,
            elasticity: 0.05,
        })
        .expect("lower body should build");

    world
        .set_body_damping(upper, 0.3, 2.0)
        .expect("damping should succeed");
    world
        .set_body_damping(lower, 0.3, 2.0)
        .expect("damping should succeed");

    let joint = world
        .create_spherical_joint(&SphericalJointDesc {
            body_a: upper,
            body_b: lower,
            anchor_a: Vec3::new(0.0, -0.3, 0.0),
            anchor_b: Vec3::new(0.0, 0.3, 0.0),
            limits_x: [-1.0, 1.0],
            limits_y: [-0.5, 0.5],
            limits_z: [-1.0, 1.0],
            contacts_enabled: false,
        })
        .expect("spherical joint should build");

    // Push the upper limb sideways so the pair swings and tumbles onto the floor.
    world
        .apply_impulse(upper, &Vec3::new(15.0, 0.0, 0.0))
        .expect("impulse should succeed");

    for _ in 0..90 {
        world.step(1.0 / 60.0).expect("step should succeed");
    }

    let upper_t = world.body_transform(upper).expect("upper transform");
    let lower_t = world.body_transform(lower).expect("lower transform");
    let separation = upper_t.position.subtract(&lower_t.position).length();
    assert!(
        separation < 0.75,
        "jointed bodies should remain tethered near 0.6 m center distance, got {separation}"
    );
    assert!(
        upper_t.position.x > 0.2,
        "impulse should have carried the jointed pair along +X, got {}",
        upper_t.position.x
    );

    world.remove_joint(joint).expect("joint removal");
    world.remove_dynamic_body(upper).expect("upper removal");
    world.remove_dynamic_body(lower).expect("lower removal");
}

#[test]
fn debris_bodies_land_on_floor_but_do_not_block_raycasts() {
    let mut world = RapierWorld::new();
    world
        .create_static_collider(&StaticColliderDesc {
            entity_id: None,
            transform: PhysicsTransform::IDENTITY,
            shape: PrimitiveShape::Plane { half_extents: None },
        })
        .expect("floor");

    let debris = world
        .create_dynamic_body(&DynamicBodyDesc {
            entity_id: EntityId::new(900),
            transform: PhysicsTransform::new(Vec3::new(0.0, 1.0, 0.0), Quaternion::IDENTITY),
            shape: PrimitiveShape::Box {
                half_extents: Vec3::new(0.4, 0.4, 0.4),
            },
            mass_kg: 4.0,
            friction: 0.8,
            elasticity: 0.05,
        })
        .expect("debris body");
    world.set_body_debris(debris).expect("mark as debris");

    // Ray straight through the debris box should ignore it.
    let hit = world
        .raycast(&RayQuery {
            origin: Vec3::new(0.0, 1.0, -3.0),
            direction: Vec3::new(0.0, 0.0, 1.0),
            max_distance: 10.0,
            ignored_entity: None,
        })
        .expect("raycast");
    assert!(
        hit.is_none(),
        "debris collider should not intercept gameplay raycasts, got {hit:?}"
    );

    for _ in 0..90 {
        world.step(1.0 / 60.0).expect("step");
    }
    let pos = world.body_transform(debris).expect("transform").position;
    assert!(
        pos.y > 0.25 && pos.y < 0.6,
        "debris should still collide with the static floor, got y={}",
        pos.y
    );
}
