// TODO try to get this as close as possible to being implemented and efficiently update

#[component]
fn App() -> impl View {
    let counter = signal(0);

    view! {
        Window {
            title: "RUUI Counter",
            width: 500,
            height: 300,
            Column {
                Text { value: move || format!("Count: {}", counter.get()), }
                Row {
                    spacing: 8,
                    Button {
                        text: "Increment",
                        on_click: move || counter.update(|value| *value += 1),
                    }
                    Button {
                        text: "Decrement",
                        on_click: move || counter.update(|value| *value -= 1),
                    }
                }
            }
        }
    }
}
fn main() {
    ruui::run(App);
}
