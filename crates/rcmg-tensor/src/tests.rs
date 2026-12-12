use super::*;

#[test]
fn test_zeros() {
    let tensor = Tensor::zeros(alloc::vec![2, 3]);
    assert_eq!(tensor.shape, alloc::vec![2, 3]);
    assert_eq!(tensor.size(), 6);
    assert_eq!(tensor.data, alloc::vec![0.0; 6]);
}

#[test]
fn test_ones() {
    let tensor = Tensor::ones(alloc::vec![2, 2]);
    assert_eq!(tensor.shape, alloc::vec![2, 2]);
    assert_eq!(tensor.data, alloc::vec![1.0; 4]);
}

#[test]
fn test_from_slice() {
    let data = [1.0, 2.0, 3.0, 4.0];
    let tensor = Tensor::from_slice(&data, alloc::vec![2, 2]).unwrap();
    assert_eq!(tensor.shape, alloc::vec![2, 2]);
    assert_eq!(tensor.data, alloc::vec![1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn test_from_slice_invalid() {
    let data = [1.0, 2.0, 3.0];
    let tensor = Tensor::from_slice(&data, alloc::vec![2, 2]);
    assert!(tensor.is_none());
}

#[test]
fn test_scalar() {
    let tensor = Tensor::scalar(42.0);
    assert_eq!(tensor.rank(), 0);
    assert_eq!(tensor.size(), 1);
    assert_eq!(tensor.data[0], 42.0);
}

#[test]
fn test_rank() {
    let tensor = Tensor::zeros(alloc::vec![2, 3, 4]);
    assert_eq!(tensor.rank(), 3);
}

#[test]
fn test_get_set() {
    let mut tensor = Tensor::zeros(alloc::vec![2, 3]);
    assert!(tensor.set(&[1, 2], 5.0));
    assert_eq!(tensor.get(&[1, 2]), Some(5.0));
}

#[test]
fn test_get_out_of_bounds() {
    let tensor = Tensor::zeros(alloc::vec![2, 3]);
    assert_eq!(tensor.get(&[2, 0]), None);
    assert_eq!(tensor.get(&[0, 3]), None);
}

#[test]
fn test_reshape() {
    let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], alloc::vec![2, 3]).unwrap();
    let reshaped = tensor.reshape(alloc::vec![3, 2]).unwrap();
    assert_eq!(reshaped.shape, alloc::vec![3, 2]);
    assert_eq!(reshaped.data, tensor.data);
}

#[test]
fn test_reshape_invalid() {
    let tensor = Tensor::zeros(alloc::vec![2, 3]);
    let reshaped = tensor.reshape(alloc::vec![2, 2]);
    assert!(reshaped.is_none());
}

#[test]
fn test_transpose() {
    let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let transposed = tensor.transpose().unwrap();
    assert_eq!(transposed.shape, alloc::vec![2, 2]);
    assert_eq!(transposed.get(&[0, 0]), Some(1.0));
    assert_eq!(transposed.get(&[0, 1]), Some(3.0));
    assert_eq!(transposed.get(&[1, 0]), Some(2.0));
    assert_eq!(transposed.get(&[1, 1]), Some(4.0));
}

#[test]
fn test_add() {
    let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let b = Tensor::from_slice(&[5.0, 6.0, 7.0, 8.0], alloc::vec![2, 2]).unwrap();
    let c = a.add(&b).unwrap();
    assert_eq!(c.data, alloc::vec![6.0, 8.0, 10.0, 12.0]);
}

#[test]
fn test_mul() {
    let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let b = Tensor::from_slice(&[2.0, 2.0, 2.0, 2.0], alloc::vec![2, 2]).unwrap();
    let c = a.mul(&b).unwrap();
    assert_eq!(c.data, alloc::vec![2.0, 4.0, 6.0, 8.0]);
}

#[test]
fn test_scale() {
    let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let b = a.scale(2.0);
    assert_eq!(b.data, alloc::vec![2.0, 4.0, 6.0, 8.0]);
}

#[test]
fn test_sum_all() {
    let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let sum = tensor.sum(None);
    assert_eq!(sum.data[0], 10.0);
}

#[test]
fn test_sum_axis() {
    let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let sum = tensor.sum(Some(0));
    assert_eq!(sum.shape, alloc::vec![2]);
    assert_eq!(sum.data, alloc::vec![4.0, 6.0]);
}

#[test]
fn test_mean_all() {
    let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let mean = tensor.mean(None);
    assert_eq!(mean.data[0], 2.5);
}

#[test]
fn test_mean_axis() {
    let tensor = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let mean = tensor.mean(Some(0));
    assert_eq!(mean.shape, alloc::vec![2]);
    assert_eq!(mean.data, alloc::vec![2.0, 3.0]);
}

#[test]
fn test_max_all() {
    let tensor = Tensor::from_slice(&[1.0, 4.0, 2.0, 3.0], alloc::vec![2, 2]).unwrap();
    let max = tensor.max(None);
    assert_eq!(max.data[0], 4.0);
}

#[test]
fn test_min_all() {
    let tensor = Tensor::from_slice(&[1.0, 4.0, 2.0, 3.0], alloc::vec![2, 2]).unwrap();
    let min = tensor.min(None);
    assert_eq!(min.data[0], 1.0);
}

#[test]
fn test_matmul() {
    let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let b = Tensor::from_slice(&[2.0, 0.0, 1.0, 2.0], alloc::vec![2, 2]).unwrap();
    let c = a.matmul(&b).unwrap();
    assert_eq!(c.shape, alloc::vec![2, 2]);
    assert_eq!(c.get(&[0, 0]), Some(4.0));
    assert_eq!(c.get(&[0, 1]), Some(4.0));
    assert_eq!(c.get(&[1, 0]), Some(10.0));
    assert_eq!(c.get(&[1, 1]), Some(8.0));
}

#[test]
fn test_matmul_invalid() {
    let a = Tensor::from_slice(&[1.0, 2.0, 3.0, 4.0], alloc::vec![2, 2]).unwrap();
    let b = Tensor::from_slice(&[1.0, 2.0, 3.0], alloc::vec![3, 1]).unwrap();
    let c = a.matmul(&b);
    assert!(c.is_none());
}

#[test]
fn test_broadcast_to() {
    let tensor = Tensor::from_slice(&[1.0, 2.0], alloc::vec![2, 1]).unwrap();
    let broadcasted = tensor.broadcast_to(&[2, 3]).unwrap();
    assert_eq!(broadcasted.shape, alloc::vec![2, 3]);
    assert_eq!(broadcasted.get(&[0, 0]), Some(1.0));
    assert_eq!(broadcasted.get(&[0, 1]), Some(1.0));
    assert_eq!(broadcasted.get(&[0, 2]), Some(1.0));
    assert_eq!(broadcasted.get(&[1, 0]), Some(2.0));
}

#[test]
fn test_can_broadcast() {
    assert!(
        Tensor::zeros(alloc::vec![2, 1])
            .broadcast_to(&[2, 3])
            .is_some()
    );
    assert!(
        Tensor::zeros(alloc::vec![1, 3])
            .broadcast_to(&[2, 3])
            .is_some()
    );
    assert!(
        !Tensor::zeros(alloc::vec![2, 3])
            .broadcast_to(&[2, 4])
            .is_some()
    );
}
