use super::*;
use crate::assembly::ComponentId;

#[test]
fn standard_and_mechanical_mates_keep_their_contracts() {
    let coincident = MateConstraint::new_coincident(
        MateEntity::planar_face(ComponentId::new(1), 100),
        MateEntity::planar_face(ComponentId::new(2), 200),
        Alignment::Aligned,
    );
    assert!(coincident.is_valid());
    assert_eq!(coincident.constrained_dof(), 3);
    let gear = MateConstraint::new_gear(
        MateEntity::axis(ComponentId::new(1), 1),
        MateEntity::axis(ComponentId::new(2), 2),
        2.0,
        false,
    );
    assert!(gear.is_valid());
    assert_eq!(gear.constrained_dof(), 1);
}

#[test]
fn belt_chain_accepts_a_multi_pulley_topology() {
    let entities = (1..=4).map(|id| MateEntity::axis(ComponentId::new(id), id)).collect();
    let mate = MateConstraint::new_belt_chain(entities, 12.0);
    assert!(mate.is_valid());
}

#[test]
fn newly_exposed_constructors_are_valid() {
    let first = MateEntity::planar_face(ComponentId::new(1), 1);
    let second = MateEntity::planar_face(ComponentId::new(2), 2);
    assert!(MateConstraint::new_fixed(first.clone(), second.clone()).is_valid());
    assert!(MateConstraint::new_limit_angle(first.clone(), second.clone(), -1.0, 1.0).is_valid());
    assert!(MateConstraint::new_profile_center(first, second).is_valid());
}
