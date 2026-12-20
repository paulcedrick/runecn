//! Alert as screen readers and a pointer meet it.

use rune::{Cx, El, Env, Runtime, col};
use runecn::theme;
use runecn::ui::alert::Alert;
use runecn::ui::button::{Button, ButtonSize};

fn view(_: &u32, _: &mut Cx<u32>) -> El {
    let k = theme::kit(false);
    let retry = Button::new("Retry")
        .size(ButtonSize::Xs)
        .on_press(|presses: &mut u32| *presses += 1)
        .build(&k)
        .key("retry");
    col().child(
        Alert::new()
            .title("Payment failed")
            .description("Check your payment method and try again.")
            .action(retry)
            .build(&k),
    )
}

#[test]
fn it_is_announced_and_its_action_can_be_pressed() {
    let env = Env {
        system_dark: false,
        scale: 2.0,
    };
    let mut rt = Runtime::new(0, view, (320.0, 160.0), env);
    rt.frame(1.0 / 60.0);
    assert!(rt.elements().iter().any(|e| e.role == "alert"));
    let (x, y) = rt.find("retry").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state, 1);
}
