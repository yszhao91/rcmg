use super::support::*;
#[test]
fn lu_matches_known_solution() {
    let r = run(
        "linear-solve",
        json!({"matrix":[4,1,0,1,3,1,0,1,2],"rhs":[6,10,8]}),
    );
    for (i, x) in [1., 2., 3.].iter().enumerate() {
        close(&r["summary"]["solution"][i], *x, 1e-5);
    }
    close(&r["summary"]["residual"], 0., 1e-5);
}
#[test]
fn lu_column_major_contract_is_not_hidden_by_a_symmetric_matrix() {
    let r = run(
        "linear-solve",
        json!({"matrix":[2,0,1,1,3,0,0,1,4],"rhs":[4,9,13]}),
    );
    for (i, x) in [1., 2., 3.].iter().enumerate() {
        close(&r["summary"]["solution"][i], *x, 1e-5);
    }
    close(&r["summary"]["residual"], 0., 1e-5);
}
#[test]
fn integration_matches_analytic() {
    let r = run("integration", json!({"a":0,"b":1,"intervals":16}));
    for name in ["simpson", "gauss5"] {
        close(&r["summary"][name], 1. / 3., 1e-12);
    }
}
#[test]
fn tensor_is_real_matrix_product() {
    let r = run("tensor-matmul", json!({"a":[1,2,3,4],"b":[5,6,7,8]}));
    assert_eq!(r["summary"]["product"], json!([19., 22., 43., 50.]));
}
#[test]
fn normal_pdf_has_known_peak() {
    let r = run("normal-distribution", json!({"mean":0,"sigma":1}));
    close(&r["scene"]["lines"][0]["points"][64][1], 0.3989422804, 1e-7);
}
#[test]
fn optimization_returns_near_target() {
    let r = run(
        "optimization",
        json!({"start":[4,-3,2],"target":[0,0,0],"rate":0.1,"iterations":128}),
    );
    close(&r["summary"]["error"], 0., 1e-5);
}
#[test]
fn lcp_reports_convergence_and_budget_exhaustion() {
    let r = run(
        "bounded-lcp",
        json!({"bias":[-1,-1],"upper":10,"iterations":128}),
    );
    assert_eq!(r["summary"]["converged"], true);
    for i in 0..2 {
        close(&r["summary"]["variables"][i], 1., 1e-7);
    }
    let limited = run(
        "bounded-lcp",
        json!({"bias":[-1,-1],"upper":10,"iterations":1}),
    );
    assert_eq!(limited["summary"]["converged"], false);
    let capped = run(
        "bounded-lcp",
        json!({"bias":[-1,-1],"upper":0.5,"iterations":128}),
    );
    close(&capped["summary"]["variables"][0], 0.5, 1e-9);
}
