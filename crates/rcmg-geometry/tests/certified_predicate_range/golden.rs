//! 固定随机种子的独立Fraction金值；生成器不调用被测Rust实现。
use rcmg_geometry::{PredicateSign, orient2d_sign};
#[test]
fn independent_fraction_golden_cases() {
    let cases = [
        (
            [
                [0xc1e51593c0000000, 0xb8f3dbff80000000],
                [0xc02e2da020000000, 0x3bffcb59a0000000],
                [0xbb16570960000000, 0xbc7d7004c0000000],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x44d2e38000000000, 0x407229c980000000],
                [0x44ad1d0260000000, 0x435937b320000000],
                [0x4765ef0fc0000000, 0xc1bbacb800000000],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x457aa05840000000, 0x446e5d8260000000],
                [0xc53ec9aa00000000, 0x3c498c94a0000000],
                [0xb8713802e0000000, 0x44f41d5c00000000],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x463c0189e0000000, 0xc3ffae11a0000000],
                [0x3c133558a0000000, 0x3e61860280000000],
                [0xc5b8270160000000, 0x3d607c40c0000000],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0x3bb6c4f620000000, 0xbe1add55e0000000],
                [0xb94fc56960000000, 0x45295503c0000000],
                [0xc4060ea2a0000000, 0xc683d7db80000000],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0xbc8c12f5a0000000, 0xc060b25e00000000],
                [0x409379bda0000000, 0x3bd93bc0a0000000],
                [0x3d4a435b00000000, 0x43b79e4b80000000],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0x3f0ef594a0000000, 0x42fe5f0540000000],
                [0x3a2972b7e0000000, 0x4271a348c0000000],
                [0xbe4671a9a0000000, 0xbd1b005920000000],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0xc5103a1260000000, 0x41136439c0000000],
                [0x3f66d2ce40000000, 0xc45cbc3ca0000000],
                [0x46691588e0000000, 0xbdb88ee580000000],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0x4250dd6ae0000000, 0xbad66acdc0000000],
                [0x3a2d365760000000, 0xba322187e0000000],
                [0xb9b5c85440000000, 0xc377ef8f40000000],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0xc5c92a72a0000000, 0xc333de48a0000000],
                [0x40cfb7ab00000000, 0x3bd6a18ce0000000],
                [0x3b6c87de80000000, 0xc6f96fc140000000],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x45ba034200000000, 0x3c0a2c3f20000000],
                [0x3f332b0ce0000000, 0x4623b99360000000],
                [0x4664eb2920000000, 0x452e7e71c0000000],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x468af54000000000, 0x4201c13260000000],
                [0xbed8404e00000000, 0xc3f283acc0000000],
                [0x3e5421c4c0000000, 0x3c8ad34960000000],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0xbb7ad59904c09c82, 0xbb0445719ba3bec0],
                [0xbb6ae889950f7235, 0x48316fcda382317b],
                [0x41891c52fd4bd174, 0xc11e89c263d9ef27],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0xbd058c0c61f0247f, 0x362cd04bbe5b1aef],
                [0x3863739728669a47, 0x49e7a79624abbd30],
                [0xc150e7fc783c6c26, 0xbf7ff7ab09f3703a],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0xc8f5e753943c4717, 0x382a433ef736a75b],
                [0x467c356b350d1391, 0xbdd8cd9e785385ef],
                [0xc2b90aee59512065, 0xb79bd8b74a31ca34],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0x37d6cff1cbb42c68, 0xbbc3b51df9cb0aa1],
                [0xc504b3fbf5213b1e, 0x3b45df59e047f6cc],
                [0xc4ce511b0a4dd665, 0x387393583a0dcb7b],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x3e66693cabc4e9af, 0xb775cd31ee9e4d61],
                [0xc9c64caff49716d7, 0xb728342c3d3fcda2],
                [0x444450d597756b89, 0x3789fe479b5c255b],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x3ef94c88605a2851, 0x41de952c575ce17e],
                [0xc941dac7b37549ef, 0x4971d6c765ab9a07],
                [0x40283a91fb9d8f95, 0x36b3311dfb555a04],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0x48d7550f84d370de, 0xbd6b212b8bee8ae0],
                [0x4a167de478f8ffa7, 0x3d60514bb465f5ca],
                [0xb8cddaa341d6ba0f, 0x3b77a424e5019bcb],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0x39c2468cd8049f41, 0x4261b95c8823035c],
                [0x3e04ce2b791a217e, 0x452193fc779555b0],
                [0x3c7f1f2ce1161dad, 0xc55efded58d20b9b],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x3ef13f71eaa2cd3e, 0x42b134b31b1474a4],
                [0x35ba63418fcb3b00, 0x44a008720dd74f7d],
                [0xc7c363e1261747fd, 0xb9f39da30df796fe],
            ],
            PredicateSign::Positive,
        ),
        (
            [
                [0x3c4b08f72d82325d, 0x43098f1449f21015],
                [0x48fd774018dadbaa, 0xbd08b0ff21f0281b],
                [0x368060844ffff470, 0xbe588a1b3bdb7b9e],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0xbf60d70cc8f8cd3b, 0xbaec21d0f995dc5a],
                [0xc921ed466b8e2e72, 0xbbdb6da9c347f558],
                [0xc40b570c1ddb21b1, 0xb858800eb4334b00],
            ],
            PredicateSign::Negative,
        ),
        (
            [
                [0x37dd2f2af4dd23c5, 0x4627106d950f37cf],
                [0xc7eda96c0cece1bb, 0x3ee44021775dc76e],
                [0xc27bebad5bd230b7, 0x3b3ff697e65afccb],
            ],
            PredicateSign::Positive,
        ),
    ];
    for (raw, expected) in cases {
        let [a, b, c] = raw.map(|point| point.map(f64::from_bits));
        assert_eq!(orient2d_sign(a, b, c).unwrap().sign, expected);
    }
}
