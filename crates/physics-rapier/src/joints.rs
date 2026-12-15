use physics_api::{PhysicsError, PhysicsHandle, SphericalJointDesc};
use rapier3d::prelude::{JointAxis, RigidBodyHandle, SphericalJointBuilder};

use crate::{
    conversions, validation,
    world::{RapierWorld, WorldObject},
};

/// Connects two dynamic bodies with a bounded spherical (ball-and-socket) joint.
pub(super) fn create_spherical(
    world: &mut RapierWorld,
    description: &SphericalJointDesc,
) -> Result<PhysicsHandle, PhysicsError> {
    validation::validate_vec3(&description.anchor_a, "joint anchor_a")?;
    validation::validate_vec3(&description.anchor_b, "joint anchor_b")?;
    validate_limits(description.limits_x, "joint limits_x")?;
    validate_limits(description.limits_y, "joint limits_y")?;
    validate_limits(description.limits_z, "joint limits_z")?;

    if description.body_a == description.body_b {
        return Err(PhysicsError::InvalidDescription(
            "joint cannot connect a body to itself".into(),
        ));
    }

    let body_a = dynamic_body_handle(world, description.body_a)?;
    let body_b = dynamic_body_handle(world, description.body_b)?;
    let handle = world.allocate_handle()?;

    let joint = SphericalJointBuilder::new()
        .local_anchor1(conversions::to_vector(&description.anchor_a))
        .local_anchor2(conversions::to_vector(&description.anchor_b))
        .limits(JointAxis::AngX, description.limits_x)
        .limits(JointAxis::AngY, description.limits_y)
        .limits(JointAxis::AngZ, description.limits_z)
        .contacts_enabled(description.contacts_enabled)
        .build();

    let joint_handle = world.impulse_joints.insert(body_a, body_b, joint, true);
    world
        .objects
        .insert(handle, WorldObject::Joint(joint_handle));
    Ok(handle)
}

/// Removes a previously created joint. If one of its attached bodies was already
/// removed, Rapier has already cleaned up the underlying joint, so removing the
/// wrapper handle still succeeds cleanly.
pub(super) fn remove(world: &mut RapierWorld, handle: PhysicsHandle) -> Result<(), PhysicsError> {
    let joint_handle = match world.objects.get(&handle) {
        Some(WorldObject::Joint(joint)) => *joint,
        _ => return Err(PhysicsError::InvalidHandle(handle)),
    };
    world.impulse_joints.remove(joint_handle, true);
    world.objects.remove(&handle);
    Ok(())
}

fn dynamic_body_handle(
    world: &RapierWorld,
    handle: PhysicsHandle,
) -> Result<RigidBodyHandle, PhysicsError> {
    match world.objects.get(&handle) {
        Some(WorldObject::DynamicBody { body, .. }) => Ok(*body),
        _ => Err(PhysicsError::InvalidHandle(handle)),
    }
}

fn validate_limits(limits: [f32; 2], name: &str) -> Result<(), PhysicsError> {
    if !limits[0].is_finite() || !limits[1].is_finite() || limits[0] > limits[1] {
        return Err(PhysicsError::InvalidDescription(format!(
            "{name} must be finite with min <= max"
        )));
    }
    Ok(())
}
