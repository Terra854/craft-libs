#[trial]
fn hand_scroll_all_hover_evidence() {
    use craft_behavior::Mixed;
    use craft_ui::canvas::NavigateBar;
    use craft_ui::contract::tooltip::DELAY;
    use craft_ui::testing::{access, snapshot::Renderer};

    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plan/sol1-4705-hover");
    let mut renderer = Renderer::new();
    let mut evidence = String::new();
    for initial in [false, true] {
        let options = Rc::new(RefCell::new(NavigationOptions::default()));
        options.borrow_mut().scroll_all_windows = initial;
        let shown = Rc::clone(&options);
        let mut fixture = Fixture::new(move |ui| {
            craft_ui::sections::Panel::new("Hand options").show(ui, |ui, _| {
                NavigateBar::hand(&mut shown.borrow_mut()).show(ui);
            });
        });
        fixture.window(Vec2::new(660.0, 180.0)).record_paint().settle();
        let read = |fixture: &Fixture| {
            let target = fixture.by_label("Scroll All Windows").expect("the checkbox retains its accessible name");
            let tree = fixture.tree();
            assert_eq!(access::name(tree, target.node), Some("Scroll All Windows"));
            assert_eq!(tree.role_of(target.node), Some(Role::CHECK_BOX));
            (target, tree.toggled_of(target.node))
        };
        let (checkbox, before) = read(&fixture);
        assert_eq!(before, Some(Mixed::Same(initial)));
        assert!(!fixture.texts().iter().any(|run| run.text == "Scroll all open document windows when using the hand tool"));
        fixture.frame(vec![pointer::moved(checkbox.center())]).advance(DELAY).settle();
        assert!(
            fixture.texts().iter().any(|run| run.text == "Scroll all open document windows when using the hand tool"),
            "hover paints the explanatory text"
        );
        let (_, after_hover) = read(&fixture);
        assert_eq!(after_hover, before, "hover does not change the checkbox's accessible state");
        assert_eq!(options.borrow().scroll_all_windows, initial);
        let paint = fixture.take_paint().expect("paint was recorded");
        renderer
            .render(fixture.ctx(), paint)
            .expect("offscreen render")
            .save(out.join(if initial { "checked-hover.png" } else { "unchecked-hover.png" }))
            .expect("save evidence");
        renderer.finish();
        evidence.push_str(&format!(
            "initial={initial}: name=Scroll All Windows; role=CHECK_BOX; before={before:?}; after_hover={after_hover:?}; bound={initial}\n"
        ));
        fixture.click(&checkbox).settle();
        let (_, after_click) = read(&fixture);
        assert_eq!(after_click, Some(Mixed::Same(!initial)));
        assert_eq!(options.borrow().scroll_all_windows, !initial);
        evidence.push_str(&format!("after click: name=Scroll All Windows; role=CHECK_BOX; state={after_click:?}; bound={}\n", !initial));
    }
    std::fs::write(out.join("accessibility.txt"), evidence).expect("save accessibility observations");
}
