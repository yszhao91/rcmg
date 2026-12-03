//! 七域 N4：事件定位预算、非有限内部值与原方向/终止合同。
//! y'=1 的解析解为 y=t，不将积分器或另一求根器作为 oracle。
use rcmg_calculus::{
    EventDirection, OdeEvent, OdeOptions, OdeSolution, OdeSolveError, OdeTermination, solve_rk45,
};

struct LinearEvent {
    target: f64,
    direction: EventDirection,
    terminal: bool,
}

impl OdeEvent for LinearEvent {
    fn name(&self) -> &str {
        "linear_crossing"
    }
    fn value(&self, _time: f64, state: &[f64]) -> f64 {
        state[0] - self.target
    }
    fn direction(&self) -> EventDirection {
        self.direction
    }
    fn terminal(&self) -> bool {
        self.terminal
    }
}

fn terminal(target: f64) -> LinearEvent {
    LinearEvent {
        target,
        direction: EventDirection::Any,
        terminal: true,
    }
}

// 精确零正控直接使用可表示时间，避免把RK状态舍入误差算成定位失败。
struct TimeEvent(f64);

impl OdeEvent for TimeEvent {
    fn name(&self) -> &str {
        "time_crossing"
    }
    fn value(&self, time: f64, _state: &[f64]) -> f64 {
        time - self.0
    }
    fn terminal(&self) -> bool {
        true
    }
}

fn options(iterations: u16) -> OdeOptions {
    OdeOptions {
        initial_step: 1.0,
        maximum_step: 1.0,
        maximum_event_iterations: iterations,
        event_time_tolerance: 1.0e-10,
        ..Default::default()
    }
}

fn solve(
    start: f64,
    end: f64,
    events: &[&dyn OdeEvent],
    options: OdeOptions,
) -> Result<OdeSolution, OdeSolveError<()>> {
    solve_rk45(start, &[start], end, |_, _| Ok(vec![1.0]), events, options)
}

fn assert_event(solution: &OdeSolution, target: f64, tolerance: f64) {
    assert_eq!(solution.termination, OdeTermination::TerminalEvent);
    let event = solution.events.last().expect("终止事件必须有记录");
    assert!(
        (event.time - target).abs() <= tolerance,
        "错误事件：{event:?}"
    );
    assert!((event.state[0] - event.time).abs() <= 1.0e-14);
    assert_eq!(solution.samples.last().unwrap().time, event.time);
}

#[test]
fn exhausted_event_budget_cannot_publish_a_false_success() {
    let configuration = options(1);
    let result = solve(0.0, 1.0, &[&terminal(0.125)], configuration);
    assert!(
        matches!(result, Err(OdeSolveError::EventIterationLimit)),
        "{result:?}"
    );
}

#[test]
fn exact_midpoint_root_succeeds_with_one_event_iteration() {
    let solution = solve(0.0, 1.0, &[&TimeEvent(0.5)], options(1)).unwrap();
    assert_event(&solution, 0.5, 1.0e-14);
}

#[test]
fn exact_endpoint_root_does_not_require_unnecessary_bisection() {
    for target in [0.0, 1.0] {
        let solution = solve(0.0, 1.0, &[&TimeEvent(target)], options(1)).unwrap();
        assert_event(&solution, target, 1.0e-14);
    }
}

#[test]
fn final_allowed_split_may_complete_the_requested_time_bracket() {
    let configuration = OdeOptions {
        event_time_tolerance: 0.125,
        ..options(3)
    };
    // 三次分割后包围[.25,.375]，最后一轮达标不能被一概判作预算耗尽。
    let solution = solve(0.0, 1.0, &[&terminal(0.3)], configuration).unwrap();
    assert_event(&solution, 0.3, configuration.event_time_tolerance);
    assert!((0.25..=0.375).contains(&solution.events[0].time));
}

#[test]
fn sufficient_budget_and_reverse_time_preserve_event_order_and_state() {
    for (start, end, first_target, terminal_target) in
        [(0.0, 1.0, 0.25, 0.75), (1.0, 0.0, 0.75, 0.25)]
    {
        let first = LinearEvent {
            target: first_target,
            direction: EventDirection::Any,
            terminal: false,
        };
        let last = terminal(terminal_target);
        // 故意逆序提供事件，输出仍须按积分方向排序。
        let solution = solve(start, end, &[&last, &first], options(64)).unwrap();
        assert_event(&solution, terminal_target, 1.0e-10);
        assert_eq!(solution.events.len(), 2);
        assert_eq!(solution.events[0].event_index, 1);
        assert_eq!(solution.events[1].event_index, 0);
        assert!((solution.events[0].time - first_target).abs() <= 1.0e-10);
        assert!((solution.events[0].state[0] - first_target).abs() <= 1.0e-10);
    }
}

#[test]
fn event_direction_filter_remains_relative_to_integration_traversal() {
    for (start, end, direction) in [
        (0.0, 1.0, EventDirection::Falling),
        (1.0, 0.0, EventDirection::Rising),
    ] {
        let event = LinearEvent {
            target: 0.5,
            direction,
            terminal: true,
        };
        let solution = solve(start, end, &[&event], options(64)).unwrap();
        assert_eq!(solution.termination, OdeTermination::EndTime);
        assert!(solution.events.is_empty());
        assert!((solution.samples.last().unwrap().state[0] - end).abs() <= 1.0e-14);
    }
}

struct NonFiniteInterior(f64);

impl OdeEvent for NonFiniteInterior {
    fn name(&self) -> &str {
        "nonfinite_interior"
    }
    fn value(&self, time: f64, _state: &[f64]) -> f64 {
        if time == 0.5 { self.0 } else { time - 0.125 }
    }
    fn terminal(&self) -> bool {
        true
    }
}

#[test]
fn nonfinite_interior_event_value_is_not_hidden_by_finite_endpoints() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let result = solve(0.0, 1.0, &[&NonFiniteInterior(value)], options(64));
        assert!(
            matches!(result, Err(OdeSolveError::NonFiniteValue)),
            "{result:?}"
        );
    }
}
