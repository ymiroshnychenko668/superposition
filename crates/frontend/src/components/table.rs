pub mod types;

use crate::{components::pagination::Pagination, schema::HtmlDisplay};

use self::types::{Column, Expandable, TablePaginationProps};
use leptos::*;
use serde_json::{Map, Value, json};
use superposition_types::SortBy;

#[component]
pub fn ExpandableText(
    value: String,
    formatter: types::CellFormatter,
    row: Map<String, Value>,
    class_name: String,
    is_expandable: Expandable,
) -> impl IntoView {
    let stored_value = StoredValue::new(value);
    let get_child = move |val: &str| formatter(val, &row);
    let (is_expanded_rs, is_expanded_ws) = create_signal(false);
    view! {
        <td class=format!(
            "{class_name} align-top",
        )>
            {move || {
                let value = stored_value.get_value();
                let is_expanded = is_expanded_rs.get();
                let (should_expand, displayed_text) = match is_expandable {
                    Expandable::Enabled(len) if value.len() > len => {
                        let displayed_text = if is_expanded {
                            value
                        } else {
                            value.chars().take(len).collect::<String>()
                        };
                        (true, displayed_text)
                    }
                    _ => (false, value),
                };
                view! {
                    {get_child(&displayed_text).into_view()}
                    {should_expand
                        .then(|| {
                            view! {
                                <div
                                    class=format!(
                                        "inline w-fit text-primary cursor-pointer {}",
                                        if is_expanded { "pl-2" } else { "" },
                                    )
                                    on:click=move |_| is_expanded_ws.update(|val| *val = !*val)
                                >
                                    {if is_expanded { "less" } else { "...more" }}
                                </div>
                            }
                        })}
                }
            }}
        </td>
    }
}

#[component]
pub fn Table(
    #[prop(into)] key_column: String,
    columns: Vec<Column>,
    rows: Vec<Map<String, Value>>,
    #[prop(into, default = String::new())] class: String,
    #[prop(into, default = String::new())] cell_class: String,
    #[prop(into, default = String::new())] head_class: String,
    #[prop(into, default = String::new())] body_class: String,
    #[prop(default = TablePaginationProps::default())] pagination: TablePaginationProps,
) -> impl IntoView {
    let pagination_props = StoredValue::new(pagination);
    let container_style = format!("table-scroll overflow-x-auto overflow-y-clip {class}");
    let sticky_position = |index, header| match (index, header) {
        (0, true) => "pinned sticky top-0 z-30",
        (0, false) => "pinned sticky z-20",
        (_, true) => "sticky top-0 z-20",
        _ => "",
    };
    let empty = rows.is_empty();
    let colspan = 1 + columns.iter().filter(|column| !column.hidden).count();

    view! {
        <div class=container_style tabindex="0" role="region" aria-label="Results">
            <table class="table data-table">
                <thead class=head_class>
                    <tr>
                        <th class="row-number sticky left-0 top-0 z-30" scope="col">"#"</th>

                        {columns
                            .iter()
                            .filter(|column| !column.hidden)
                            .enumerate()
                            .map(|(index, column)| {
                                let sticky_class = sticky_position(index, true);
                                let col_formatter = column.column_formatter.clone();
                                match column.sortable.clone() {
                                    types::ColumnSortable::Yes {
                                        sort_fn,
                                        sort_by,
                                        currently_sorted,
                                    } => {
                                        view! {
                                            <th
                                                class=format!(
                                                    "px-3 bg-inherit {sticky_class}",
                                                )
                                                scope="col"
                                                aria-sort=match (currently_sorted, sort_by) {
                                                    (true, SortBy::Asc) => "ascending",
                                                    (true, SortBy::Desc) => "descending",
                                                    _ => "none",
                                                }
                                            >
                                                <button
                                                    type="button"
                                                    class="flex items-center gap-1 text-left"
                                                    on:click=move |_| sort_fn.call(())
                                                >
                                                    {col_formatter(&column.name)}
                                                    {match (currently_sorted, sort_by) {
                                                        (false, _) => {
                                                            view! {
                                                                <i aria-hidden="true" class="ri-expand-up-down-fill ri-xl self-center" />
                                                            }
                                                        }
                                                        (_, SortBy::Desc) => {
                                                            view! {
                                                                <i aria-hidden="true" class="ri-arrow-down-s-fill ri-xl text-primary" />
                                                            }
                                                        }
                                                        (_, SortBy::Asc) => {
                                                            view! {
                                                                <i aria-hidden="true" class="ri-arrow-up-s-fill ri-xl text-primary" />
                                                            }
                                                        }
                                                    }}
                                                </button>
                                            </th>
                                        }
                                    }
                                    types::ColumnSortable::No => {
                                        view! {
                                            <th scope="col" class=format!(
                                                "px-3 bg-inherit {sticky_class}",
                                            )>{col_formatter(&column.name)}</th>
                                        }
                                    }
                                }
                            })
                            .collect_view()}

                    </tr>
                </thead>
                <tbody class=body_class>
                    {empty.then(|| view! {
                        <tr>
                            <td class="table-empty" colspan=colspan>
                                <span>
                                    <i class="ri-inbox-line" aria-hidden="true" />
                                    "No results"
                                </span>
                            </td>
                        </tr>
                    })}

                    {rows
                        .iter()
                        .enumerate()
                        .map(|(index, row)| {
                            let row_id = row
                                .get(&key_column)
                                .unwrap_or(&json!(""))
                                .as_str()
                                .unwrap()
                                .to_string();
                            let TablePaginationProps { enabled, current_page, count, .. } = pagination_props
                                .get_value();
                            let row_num = if enabled {
                                index as i64 + 1 + ((current_page - 1) * count)
                            } else {
                                index as i64 + 1
                            };
                            let cell_class_clone = cell_class.clone();
                            view! {
                                <tr id=row_id>
                                    <td class="row-number sticky left-0 z-20 align-top">
                                        {row_num}
                                    </td>

                                    {columns
                                        .iter()
                                        .filter(|column| !column.hidden)
                                        .enumerate()
                                        .map(move |(index, column)| {
                                            let column = column.clone();
                                            let value: String = row
                                                .get(&column.name)
                                                .unwrap_or(&Value::String(String::new()))
                                                .html_display();
                                            let sticky_class = sticky_position(
                                                index,
                                                false,
                                            );
                                            view! {
                                                <ExpandableText
                                                    value
                                                    formatter=column.formatter
                                                    row=row.clone()
                                                    class_name=format!(
                                                        "max-w-106 px-3 bg-inherit break-words {cell_class_clone} {sticky_class}",
                                                    )
                                                    is_expandable=column.expandable
                                                />
                                            }
                                        })
                                        .collect_view()}
                                </tr>
                            }
                        })
                        .collect_view()}
                </tbody>
            </table>
        </div>
        <Show when=move || {
            let pagination = pagination_props.get_value();
            pagination.enabled && pagination.total_pages > 1
        }>

            {move || {
                let TablePaginationProps { current_page, total_pages, on_page_change, .. } = pagination_props
                    .get_value();
                view! {
                    <div class="table-footer">
                        <Pagination
                            current_page=current_page
                            total_pages=total_pages
                            on_change=on_page_change
                        />
                    </div>
                }
            }}

        </Show>
    }
}
