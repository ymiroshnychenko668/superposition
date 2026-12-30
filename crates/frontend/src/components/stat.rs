use leptos::*;

#[component]
pub fn Stat(heading: &'static str, number: String) -> impl IntoView {
    view! {
        <h1 class="list-title">
            {heading}
            <span class="item-count">{number}</span>
        </h1>
    }
}
