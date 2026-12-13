// TODO try to get this as close as possible to being implemented and efficiently update
use ruui::prelude::*;


// TODO make the macro for components first the view! one can come after
#[component]
fn App() -> impl View {
    let counter = signal(0);

    // Starter/alternative. Macro should convert to this.
    Window::new()
        .title("RUUI Counter")
        // .title("RUUI Counter")
        // .width(500)
        // .height(300)
        // .child(Column::new()
        //     .child(Text::new().value(|| format!("Count: {}", counter.get())))
        //     .child(Row::new()
        //         .child(Button::new()
        //             .text("Increment")
        //             .on_click(|_| counter.update(|value| *value += 1))
        //         )
        //         .child(Button::new()
        //             .text("Decrement")
        //             .on_click(|_| counter.update(|value| *value -= 1))
        //         )
        //     )
        // )

    // Desired final option
    // TODO also consider IDE auto complete for macros, see if other libraries do it and if so how.
    //  otherwise while cleaner than the above format, its not great
    // view! {
    //     Window {
    //         title: "RUUI Counter",
    //         width: 500,
    //         height: 300,
    //         Column {
    //             Text { value: || format!("Count: {}", counter.get()), }
    //             Row {
    //                 spacing: 8,
    //                 Button {
    //                     text: "Increment",
    //                     on_click: || counter.update(|value| *value += 1),
    //                 }
    //                 Button {
    //                     text: "Decrement",
    //                     on_click: || counter.update(|value| *value -= 1),
    //                 }
    //             }
    //         }
    //     }
    // }
}

fn main() {
    ruui::run(App);
}
