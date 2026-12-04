# Hand Scroll All Windows tooltip hover evidence

Synthetic offscreen fixture for craft-libs PR #4705, responding to review 6147440058.

- Product source under test: `f5ea160a4bac44190cc70fdedc7acc6eb43e88ad`.
- Environment: Windows, Rust 1.100.0, existing `craft-ui-canvas` fixture and offscreen wgpu renderer.
- Window: 660 x 180 points, using the existing themed Panel as a synthetic opaque ground. No desktop window, private document, or third-party screenshot was used.
- `unchecked-hover.png` and `checked-hover.png` show the actual `NavigateBar::hand` control after the pointer rests through the framework's normal tooltip delay.
- `accessibility.txt` records the relevant AccessKit query before/after hover and after clicking the checkbox. The fixture asserts the accessible name and role on each read, unchanged state/binding through hover, and the opposite checked state/binding after a click.
- This evidence does not test PhotoCraft cross-window scrolling or move its dependency pin.

## Regenerate

Use a clean checkout at the product source commit above. Append `hover_fixture.rs` to `crates/ui-canvas/tests/it/canvas/navigate.rs`; it uses that test module's existing imports. Create `plan/sol1-4705-hover/` for outputs.

Run from the repository root with one Cargo build job and one test thread:

```powershell
$env:CARGO_TARGET_DIR = "$PWD/target/agent-sol1"
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_PROFILE_TEST_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$env:CARGO_BUILD_JOBS = '1'
cargo +1.100.0 test -p craft-ui-canvas --locked --test it hand_scroll_all_hover_evidence -- --test-threads=1 --nocapture
```

The outputs appear in `plan/sol1-4705-hover/`. Remove the appended fixture afterward. The actual PR source is unchanged; this evidence branch stores the temporary fixture and synthetic captures separately from the upstream-facing diff.

## Provenance

The PNGs are original synthetic renders of this repository's existing widgets, theme and test fonts. They contain only the Hand options bar and tooltip. No external image or font asset was added. These original captures and the fixture use the repository's MIT OR Apache-2.0 license; existing dependencies keep their own attribution.


Observed result: one focused trial passed, zero failed (439 filtered out). The final warm build completed in 1m41s, including package-cache waiting; the test completed in 1.55s. Both final PNGs were opened and inspected: the explanatory text is readable and fits the compact window. The checkbox's accessible name, role and initial state are preserved through hover, and clicking still toggles the bound value. The original upstream-facing source was restored afterward.
