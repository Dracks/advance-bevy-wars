use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;
use bevy_flair::prelude::*;

pub fn ui_button(text: impl Into<String>) -> impl Scene {
    let text: String = text.into();
    bsn! {
        Button
        Node
        ClassList::new("button")
        Hovered
        Children[Text::new(text)]
    }
}
