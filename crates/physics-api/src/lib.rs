//! Engine-independent physics types and the contract a physics implementation follows.
//!
//! This crate describes the physics operations needed by the game. It does not
//! perform physics itself and does not depend on Rapier or another engine.

pub mod bezier;
mod error;
mod height_field_type;
mod phantom_types;
mod physics_types;
mod primitive_shape;
mod shared_types;
mod world;

pub use bezier::{
    adaptive_sample, basis_to_quaternion, bezier_point, bezier_tangent, compute_rmf_frames,
    BezierSample, CubicBezier3, CurveFrame,
};
pub use error::PhysicsError;
pub use height_field_type::HeightFieldDesc;
pub use phantom_types::{PhantomBehavior, PhantomColliderDesc, PhantomOverlap, PhantomRayHit};
pub use physics_types::{
    CharacterDesc, CharacterMoveResult, DynamicBodyDesc, PhysicsHandle, RayHit, RayQuery,
    SphericalJointDesc, StaticColliderDesc,
};
pub use primitive_shape::{PlaneHalfExtents, PrimitiveShape};
pub use shared_types::{PhysicsTransform, Quaternion};
pub use world::PhysicsWorld;
