//! 原Vec容量复用不能覆盖未读分量；仍保全部有效位、顺序、niche及原切片API。
use rcmg_scalar::Expansion64;
#[path = "expansion_storage/reference.rs"]
mod reference;
#[test]
#[cfg(target_pointer_width = "64")]
fn native_storage_and_optional_niche_keep_original_vec_layout() {
    assert_eq!(
        core::mem::size_of::<Expansion64>(),
        core::mem::size_of::<Vec<f64>>()
    );
    assert_eq!(
        core::mem::size_of::<Option<Expansion64>>(),
        core::mem::size_of::<Option<Vec<f64>>>()
    );
}
#[test]
fn exact_components_survive_repeated_growth_clone_and_cancellation() {
    let values = (0..33)
        .map(|i| 2f64.powi(i * 54 - 1022))
        .collect::<Vec<_>>();
    let sum = values.iter().fold(Expansion64::scalar(0.), |s, &x| {
        s.add(&Expansion64::scalar(x))
    });
    assert_eq!(sum.components(), values.as_slice());
    assert_eq!(sum.sign(), 1);
    assert_eq!(sum.clone(), sum);
    assert_eq!(sum.sub(&sum.clone()).sign(), 0);
    assert_eq!(
        sum.mul(&Expansion64::scalar(1.)).components(),
        sum.components()
    );
}
#[test]
fn multiplication_keeps_small_residual_instead_of_rounded_zero() {
    let e = 2f64.powi(-27);
    let residual = Expansion64::scalar(1. + e)
        .mul(&Expansion64::scalar(1. - e))
        .sub(&Expansion64::scalar(1.));
    assert_eq!((1. + e) * (1. - e) - 1., 0.);
    assert_eq!(residual.sign(), -1);
    assert_eq!(residual.estimate(), -e * e);
}

#[test]
fn reused_buffer_is_bitwise_equal_to_original_allocating_algorithm() {
    use reference::Reference;
    let mut state = 0x52434D470206u64;
    for _ in 0..128 {
        let mut new = [Expansion64::scalar(0.), Expansion64::scalar(0.)];
        let mut old = [Reference::scalar(0.), Reference::scalar(0.)];
        for i in 0..48 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let value = (state as i64 as f64) * 2f64.powi(((state >> 54) % 65) as i32 - 96);
            let k = i % 2;
            new[k] = new[k].add(&Expansion64::scalar(value));
            old[k] = old[k].add(&Reference::scalar(value));
        }
        for (actual, expected) in [
            (new[0].add(&new[1]), old[0].add(&old[1])),
            (new[0].sub(&new[1]), old[0].sub(&old[1])),
            (new[0].mul(&new[1]), old[0].mul(&old[1])),
        ] {
            assert_eq!(
                actual
                    .components()
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                expected.0.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
            );
        }
    }
}
