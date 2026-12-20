//! Avatar while its picture loads, once it has, and when it can't.

use std::sync::Arc;

use rune::{Cx, El, Env, Image, ImageCache, Runtime, col};
use runecn::theme;
use runecn::ui::avatar::Avatar;

const FACE: &[u8] = include_bytes!("../../../gallery/assets/face-1.png");

fn view(face: &Image, _: &mut Cx<Image>) -> El {
    let k = theme::kit(false);
    col().child(Avatar::new("AL").image(face, "Ada Lovelace").build(&k))
}

/// The initials on screen, and the name of the picture on screen.
fn shown(face: Image) -> (bool, Option<String>) {
    let env = Env {
        system_dark: false,
        scale: 2.0,
    };
    let mut rt = Runtime::new(face, view, (80.0, 80.0), env);
    rt.frame(1.0 / 60.0);
    let elements = rt.elements();
    let initials = elements.iter().any(|e| e.text.as_deref() == Some("AL"));
    let picture = elements.iter().find(|e| e.role == "img");
    (initials, picture.and_then(|e| e.accessible_name.clone()))
}

#[test]
fn a_loaded_picture_replaces_the_initials_and_says_who_it_is() {
    let face = ImageCache::new(Arc::new(|| {})).load(FACE);
    face.wait().unwrap();
    assert_eq!(shown(face), (false, Some("Ada Lovelace".into())));
}

#[test]
fn a_broken_picture_leaves_the_initials() {
    let face = ImageCache::new(Arc::new(|| {})).load(&b"not a picture"[..]);
    face.wait().unwrap_err();
    assert_eq!(shown(face), (true, None));
}
