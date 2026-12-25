//! The rows of the life of an instance (CUT-ai-actors section 4): every line of the table, the timer rule, STOP and the restart.
//! Pattern: Conformance rows over the pure core with a fixed clock; no network, no provider, no account.

use fs_kernel_types::{FixedClock, Utc};
use fs_module_ai_sessions::{Event, InstanceRef, Refusal, RestartAll, Session, StageName};

const MARGIN: u64 = 60_000;
/// The cache of the last turn ends at 10 minutes.
const END: i64 = 600_000;
const MARGIN_I: i64 = 60_000;

fn at(ms: i64) -> FixedClock {
    FixedClock::at(Utc::from_millis(ms))
}

fn go(s: &mut Session, event: Event, now: i64) -> Result<StageName, Refusal> {
    s.handle(event, &at(now), Some(Utc::from_millis(END)), MARGIN)
}

fn ok(s: &mut Session, event: Event, now: i64) -> StageName {
    go(s, event, now).expect("the state takes the event")
}

/// A session after one finished turn: Idle, something written.
fn idle() -> Session {
    let mut s = Session::new();
    assert_eq!(ok(&mut s, Event::Message, 0), StageName::Working);
    assert_eq!(ok(&mut s, Event::TurnEnded, 1_000), StageName::Idle);
    s
}

#[test]
fn t1_ready_working_idle_and_back() {
    let mut s = idle();
    assert!(s.written_since_handoff());
    assert_eq!(ok(&mut s, Event::Message, 2_000), StageName::Working);
    assert_eq!(ok(&mut s, Event::TurnEnded, 3_000), StageName::Idle);
}

#[test]
fn t2_the_timer_moves_idle_to_handoff_due_only_near_the_cache_end_and_only_when_written() {
    let mut s = idle();
    // far from the end: nothing happens
    assert_eq!(ok(&mut s, Event::Tick, END - MARGIN_I - 1), StageName::Idle);
    // inside the margin and something was written: the handoff is due
    assert_eq!(
        ok(&mut s, Event::Tick, END - MARGIN_I),
        StageName::HandoffDue
    );
}

#[test]
fn t3_a_stored_handoff_empties_the_written_flag_and_a_new_session_fills_it_again() {
    let mut s = idle();
    ok(&mut s, Event::Tick, END - MARGIN_I);
    ok(&mut s, Event::HandoffTurnSent, END - MARGIN_I);
    assert_eq!(
        ok(&mut s, Event::HandoffStored, END - 1_000),
        StageName::Cleared
    );
    assert!(!s.written_since_handoff());
    ok(&mut s, Event::Message, END);
    ok(&mut s, Event::TurnEnded, END + 1);
    assert!(
        s.written_since_handoff(),
        "a turn after the handoff is something written"
    );
}

#[test]
fn t4_the_cache_clock_never_fires_without_a_cache_end() {
    let mut s = idle();
    let r = s.handle(Event::Tick, &at(i64::MAX / 2), None, MARGIN);
    assert_eq!(
        r,
        Ok(StageName::Idle),
        "no cache life told: no timer, no guess"
    );
}

#[test]
fn t5_handoff_due_goes_through_handing_off_to_cleared_and_a_new_session_starts() {
    let mut s = idle();
    ok(&mut s, Event::Tick, END - MARGIN_I);
    assert_eq!(
        go(&mut s, Event::Message, END - 1),
        Err(Refusal::HandoffFirst)
    );
    assert_eq!(
        ok(&mut s, Event::HandoffTurnSent, END - MARGIN_I),
        StageName::HandingOff
    );
    assert_eq!(go(&mut s, Event::Message, END), Err(Refusal::Busy));
    assert_eq!(ok(&mut s, Event::HandoffStored, END), StageName::Cleared);
    assert!(
        !s.written_since_handoff(),
        "a stored handoff empties the written flag"
    );
    // a new session starts under the same name
    assert_eq!(ok(&mut s, Event::Message, END + 1), StageName::Working);
}

#[test]
fn t6_stop_never_asks_for_a_handoff() {
    let mut s = Session::new();
    ok(&mut s, Event::Message, 0);
    assert_eq!(ok(&mut s, Event::StopPressed, 10), StageName::Stopping);
    assert_eq!(go(&mut s, Event::Message, 11), Err(Refusal::Busy));
    assert_eq!(ok(&mut s, Event::Stopped, 12), StageName::Ready);
    // from Idle and from HandoffDue too, and always straight to Stopping
    let mut a = idle();
    assert_eq!(ok(&mut a, Event::StopPressed, 2_000), StageName::Stopping);
    let mut b = idle();
    ok(&mut b, Event::Tick, END - MARGIN_I);
    assert_eq!(ok(&mut b, Event::StopPressed, END), StageName::Stopping);
    assert_eq!(
        go(&mut Session::new(), Event::StopPressed, 0),
        Err(Refusal::NothingToStop)
    );
}

#[test]
fn t7_restart_hands_off_and_ends_ready() {
    let mut s = idle();
    assert_eq!(
        ok(&mut s, Event::RestartPressed, 2_000),
        StageName::Restarting
    );
    assert_eq!(
        ok(&mut s, Event::HandoffTurnSent, 2_001),
        StageName::HandingOff
    );
    // Restarting -> HandingOff -> Cleared -> Ready: Cleared goes on in the same step
    assert_eq!(ok(&mut s, Event::HandoffStored, 2_500), StageName::Ready);
    assert!(!s.written_since_handoff());
}

#[test]
fn t8_a_restart_of_a_ready_instance_changes_nothing() {
    let mut s = Session::new();
    assert_eq!(ok(&mut s, Event::RestartPressed, 0), StageName::Ready);
    assert!(!s.written_since_handoff());
}

#[test]
fn t9_a_running_turn_must_be_stopped_before_a_restart() {
    let mut s = Session::new();
    ok(&mut s, Event::Message, 0);
    assert_eq!(
        go(&mut s, Event::RestartPressed, 1),
        Err(Refusal::StopFirst)
    );
    assert_eq!(go(&mut s, Event::Message, 1), Err(Refusal::Busy));
    assert_eq!(s.stage(), StageName::Working, "a refusal changes nothing");
}

#[test]
fn t10_events_that_do_not_belong_to_a_state_are_refused_and_change_nothing() {
    let mut s = Session::new();
    for event in [
        Event::TurnEnded,
        Event::HandoffTurnSent,
        Event::HandoffStored,
        Event::Stopped,
    ] {
        assert_eq!(go(&mut s, event, 0), Err(Refusal::NotNow), "{event:?}");
    }
    assert_eq!(s.stage(), StageName::Ready);
}

#[test]
fn t11_restart_all_is_one_after_the_other_each_once() {
    let a = InstanceRef::new("a");
    let b = InstanceRef::new("b");
    let mut all = RestartAll::new([a.clone(), b.clone(), a.clone()]);
    assert_eq!(all.start_next(), Some(a.clone()));
    assert_eq!(all.start_next(), None, "one in flight at a time");
    assert_eq!(all.current(), Some(&a));
    assert_eq!(all.done(), Ok(a));
    assert_eq!(all.start_next(), Some(b.clone()));
    assert!(!all.finished());
    assert_eq!(all.done(), Ok(b));
    assert!(all.finished());
    assert_eq!(all.start_next(), None);
    assert_eq!(
        all.done(),
        Err(fs_module_ai_sessions::NothingInFlight),
        "nothing in flight"
    );
}
