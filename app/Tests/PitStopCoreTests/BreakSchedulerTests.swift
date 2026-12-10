import PitStopCore
import XCTest

final class BreakSchedulerTests: XCTestCase {
    private var now = Date(timeIntervalSinceReferenceDate: 0)

    /// Ticks `ticks` times, `step` seconds apart. `idle` gets the tick number, from 1.
    @discardableResult
    private func run(
        _ scheduler: BreakScheduler, ticks: Int, every step: TimeInterval = 1,
        idle: (Int) -> TimeInterval = { _ in 0 }, locked: Bool = false, heldAwake: Bool = false,
        call: Bool = false
    ) -> Phase {
        var phase: Phase?
        for tick in 1...ticks {
            now += step
            phase = scheduler.tick(SchedulerInput(
                now: now, idleSeconds: idle(tick), screenLocked: locked,
                displayHeldAwake: heldAwake, cameraOrMicInUse: call))
        }
        return phase!
    }

    func testCountsOnlyActiveTime() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        let phase = run(scheduler, ticks: 600, idle: { _ in 130 })
        guard case let .working(remaining) = phase else { return XCTFail("\(phase)") }
        XCTAssertLessThan(50 * 60 - remaining, 130)
    }

    func testAbsenceCountsAsBreak() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        run(scheduler, ticks: 600)
        XCTAssertEqual(
            run(scheduler, ticks: 300, idle: { TimeInterval($0) }), .working(remaining: 50 * 60))
        XCTAssertEqual(scheduler.stats.taken, 0)
    }

    func testLockIsAbsence() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        run(scheduler, ticks: 600)
        XCTAssertEqual(run(scheduler, ticks: 60, locked: true), .working(remaining: 40 * 60))
        XCTAssertEqual(run(scheduler, ticks: 240, locked: true), .working(remaining: 50 * 60))
    }

    func testVideoIsNotAbsence() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        XCTAssertEqual(
            run(scheduler, ticks: 600, idle: { TimeInterval($0) }, heldAwake: true),
            .working(remaining: 40 * 60))
    }

    func testDimsOverLeadTime() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        XCTAssertEqual(run(scheduler, ticks: 50 * 60 - 60), .dimming(progress: 0.5))
    }

    func testWaitsDuringCall() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        // A call keeps the screen at full brightness through the lead time too.
        XCTAssertEqual(run(scheduler, ticks: 50 * 60 - 60, call: true), .working(remaining: 60))
        XCTAssertEqual(run(scheduler, ticks: 60, call: true), .waiting)
        XCTAssertEqual(run(scheduler, ticks: 1), .dimming(progress: 0))
        XCTAssertEqual(run(scheduler, ticks: 29), .dimming(progress: 29.0 / 30))
        XCTAssertEqual(run(scheduler, ticks: 1), .prompting(snoozesLeft: 2))
    }

    func testSnoozeTwiceThenNoMore() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        XCTAssertEqual(run(scheduler, ticks: 50 * 60), .prompting(snoozesLeft: 2))
        XCTAssertEqual(scheduler.handle(.snooze, now: now), .working(remaining: 300))
        XCTAssertEqual(run(scheduler, ticks: 240), .dimming(progress: 0))
        XCTAssertEqual(run(scheduler, ticks: 60), .prompting(snoozesLeft: 1))
        XCTAssertEqual(scheduler.handle(.snooze, now: now), .working(remaining: 300))
        XCTAssertEqual(run(scheduler, ticks: 300), .prompting(snoozesLeft: 0))
        XCTAssertEqual(scheduler.handle(.snooze, now: now), .prompting(snoozesLeft: 0))
    }

    func testStrictMode() {
        var settings = Settings()
        settings.strict = true
        let scheduler = BreakScheduler(settings: settings, now: now)
        XCTAssertEqual(run(scheduler, ticks: 50 * 60), .prompting(snoozesLeft: 1))
        XCTAssertEqual(scheduler.handle(.skip, now: now), .prompting(snoozesLeft: 1))
        XCTAssertEqual(scheduler.stats.skipped, 0)
        XCTAssertEqual(scheduler.handle(.snooze, now: now), .working(remaining: 300))
        XCTAssertEqual(run(scheduler, ticks: 300), .prompting(snoozesLeft: 0))
        XCTAssertEqual(scheduler.handle(.snooze, now: now), .prompting(snoozesLeft: 0))
    }

    func testSleepIsAbsence() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        run(scheduler, ticks: 600)
        XCTAssertEqual(run(scheduler, ticks: 1, every: 3 * 3600), .working(remaining: 50 * 60))
        XCTAssertEqual(scheduler.handle(.startNow, now: now), .onBreak)
        XCTAssertEqual(run(scheduler, ticks: 1, every: 3 * 3600), .working(remaining: 50 * 60))
    }

    func testWorkingHours() {
        // Thursday 10 December 2026, 08:50 local time.
        now = Calendar.current.date(
            from: DateComponents(year: 2026, month: 12, day: 10, hour: 8, minute: 50))!
        var settings = Settings()
        settings.workingHours = WorkingHours(days: Set(2...6), start: 9 * 60, end: 17 * 60)
        let scheduler = BreakScheduler(settings: settings, now: now)
        XCTAssertEqual(run(scheduler, ticks: 599), .outsideHours)
        // The tick at 09:00:00 is the first to count.
        XCTAssertEqual(run(scheduler, ticks: 1), .working(remaining: 50 * 60 - 1))
        // Saturday noon.
        XCTAssertEqual(run(scheduler, ticks: 1, every: 51 * 3600), .outsideHours)
    }

    func testMenuActions() {
        let scheduler = BreakScheduler(settings: Settings(), now: now)
        run(scheduler, ticks: 600)
        XCTAssertEqual(scheduler.handle(.pause(60), now: now), .paused(until: now + 60))
        XCTAssertEqual(run(scheduler, ticks: 60), .working(remaining: 40 * 60))
        XCTAssertEqual(scheduler.handle(.pause(nil), now: now), .paused(until: nil))
        XCTAssertEqual(run(scheduler, ticks: 600), .paused(until: nil))
        XCTAssertEqual(scheduler.handle(.resume, now: now), .working(remaining: 40 * 60))
        XCTAssertEqual(scheduler.handle(.skip, now: now), .working(remaining: 50 * 60))
        XCTAssertEqual(scheduler.stats.skipped, 1)
        XCTAssertEqual(run(scheduler, ticks: 50 * 60), .prompting(snoozesLeft: 2))
        XCTAssertEqual(scheduler.handle(.startBreak, now: now), .onBreak)
        XCTAssertEqual(scheduler.stats.taken, 1)
        XCTAssertEqual(run(scheduler, ticks: 600, idle: { TimeInterval($0) }), .onBreak)
        XCTAssertEqual(scheduler.handle(.breakEnded, now: now), .working(remaining: 50 * 60))
    }
}
