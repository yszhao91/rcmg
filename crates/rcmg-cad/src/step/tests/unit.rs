use super::*;

#[test]
fn parses_si_length_unit_from_assigned_context() {
    let step = StepFile::parse(
        "ISO-10303-21;DATA;\
         #1=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.));\
         #2=(NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.));\
         #3=(GEOMETRIC_REPRESENTATION_CONTEXT(3) \
         GLOBAL_UNIT_ASSIGNED_CONTEXT((#1,#2)) REPRESENTATION_CONTEXT('',''));\
         #4=PRODUCT('part-001','Mounting Plate','',());\
         ENDSEC;END-ISO-10303-21;",
    )
    .expect("STEP SI 单位必须可解析");
    assert_eq!(step.source_entity_count(), 4);
    assert_eq!(step.product_name(), Some("Mounting Plate"));
    let (name, meters) = step.embedded_length_unit().expect("必须识别毫米");
    assert_eq!(name, "millimeter");
    assert!((meters - 0.001).abs() < f64::EPSILON);
}

#[test]
fn parses_conversion_based_length_unit_from_assigned_context() {
    let step = StepFile::parse(
        "ISO-10303-21;DATA;\
         #1=DIMENSIONAL_EXPONENTS(1.,0.,0.,0.,0.,0.,0.);\
         #2=(LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($,.METRE.));\
         #3=LENGTH_MEASURE_WITH_UNIT(LENGTH_MEASURE(0.0254),#2);\
         #4=(CONVERSION_BASED_UNIT('INCH',#3) LENGTH_UNIT() NAMED_UNIT(#1));\
         #5=(GEOMETRIC_REPRESENTATION_CONTEXT(3) \
         GLOBAL_UNIT_ASSIGNED_CONTEXT((#4)) REPRESENTATION_CONTEXT('',''));\
         ENDSEC;END-ISO-10303-21;",
    )
    .expect("STEP 换算单位必须可解析");
    let (name, meters) = step.embedded_length_unit().expect("必须识别英寸");
    assert_eq!(name, "inch");
    assert!((meters - 0.0254).abs() < 1e-12);
}
