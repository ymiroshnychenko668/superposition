use leptos::*;
use leptos_router::{A, use_location, use_route};
use superposition_types::{PaginatedResponse, api::workspace::WorkspaceResponse};

use crate::components::skeleton::{Skeleton, SkeletonVariant};
use crate::providers::csr_provider::use_client_side_ready;
use crate::types::{AppRoute, Envs, OrganisationId, Workspace};
use crate::utils::use_url_base;

#[derive(Clone, Copy)]
struct Navigation {
    collapsed: RwSignal<bool>,
    mobile_open: RwSignal<bool>,
    trigger: NodeRef<html::Button>,
    dismiss: NodeRef<html::Button>,
}

#[component]
pub fn SideNavCollapsedProvider(children: Children) -> impl IntoView {
    let nav = Navigation {
        collapsed: create_rw_signal(false),
        mobile_open: create_rw_signal(false),
        trigger: create_node_ref(),
        dismiss: create_node_ref(),
    };
    provide_context(nav);
    let location = use_location();
    create_effect(move |_| {
        let _ = location.pathname.get();
        nav.mobile_open.set(false);
    });
    children()
}

#[component]
pub fn Brand() -> impl IntoView {
    let base = use_url_base();
    view! {
        <A class="brand" href=format!("{base}/admin/organisations")>
            <svg width="28" height="28" viewBox="0 0 28 28" fill="currentColor" aria-hidden="true">
                <path d="M14 1 27 8 14 15 1 8Z" />
                <path d="m1 14 3.7-2L14 17l9.3-5 3.7 2-13 7Z" opacity=".76" />
                <path d="m1 20 3.7-2L14 23l9.3-5 3.7 2-13 7Z" opacity=".52" />
            </svg>
            "Superposition"
        </A>
    }
}

#[component]
pub fn MobileNavButton() -> impl IntoView {
    let nav = expect_context::<Navigation>();
    #[cfg(not(feature = "ssr"))]
    let trigger = nav.trigger;
    view! {
        <button
            type="button"
            class="icon-button mobile-menu"
            ref_=trigger
            aria-label="Open navigation"
            aria-controls="navigation"
            aria-expanded=move || nav.mobile_open.get().to_string()
            on:click=move |_| {
                nav.mobile_open.set(true);
                if let Some(button) = nav.dismiss.get_untracked() {
                    let _ = button.focus();
                }
            }
        >
            <i class="ri-menu-line" aria-hidden="true" />
        </button>
    }
}

fn create_org_routes(org: &str) -> Vec<AppRoute> {
    let base = use_url_base();
    let envs = use_context::<Envs>().unwrap();
    let default_routes = vec![AppRoute {
        key: format!("{base}/admin/{org}/workspaces"),
        path: format!("{base}/admin/{org}/workspaces"),
        icon: "ri-briefcase-line".to_string(),
        label: "Workspaces".to_string(),
    }];

    let authz_route = vec![AppRoute {
        key: format!("{base}/admin/{org}/org-authz"),
        path: format!("{base}/admin/{org}/org-authz"),
        icon: "ri-lock-2-line".to_string(),
        label: "Authorization Settings".to_string(),
    }];

    [Some(default_routes), envs.auth_z.then_some(authz_route)]
        .into_iter()
        .flatten()
        .flatten()
        .collect()
}

fn create_routes(org: &str, workspace: &str) -> Vec<AppRoute> {
    let base = use_url_base();
    let envs = use_context::<Envs>().unwrap();
    let default_routes = vec![
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/experiments"),
            path: format!("{base}/admin/{org}/{workspace}/experiments"),
            icon: "ri-test-tube-line".to_string(),
            label: "Experiments".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/experiment-groups"),
            path: format!("{base}/admin/{org}/{workspace}/experiment-groups"),
            icon: "ri-flask-line".to_string(),
            label: "Experiment Groups".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/dimensions"),
            path: format!("{base}/admin/{org}/{workspace}/dimensions"),
            icon: "ri-ruler-2-line".to_string(),
            label: "Dimensions".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/default-config"),
            path: format!("{base}/admin/{org}/{workspace}/default-config"),
            icon: "ri-tools-line".to_string(),
            label: "Default Config".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/overrides"),
            path: format!("{base}/admin/{org}/{workspace}/overrides"),
            icon: "ri-guide-line".to_string(),
            label: "Overrides".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/compare"),
            path: format!("{base}/admin/{org}/{workspace}/compare"),
            icon: "ri-arrow-left-right-line".to_string(),
            label: "Compare".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/types"),
            path: format!("{base}/admin/{org}/{workspace}/types"),
            icon: "ri-t-box-line".to_string(),
            label: "Type Templates".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/variables"),
            path: format!("{base}/admin/{org}/{workspace}/variables"),
            icon: "ri-braces-line".to_string(),
            label: "Variables".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/secrets"),
            path: format!("{base}/admin/{org}/{workspace}/secrets"),
            icon: "ri-key-2-line".to_string(),
            label: "Secrets".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/function"),
            path: format!("{base}/admin/{org}/{workspace}/function"),
            icon: "ri-code-box-line".to_string(),
            label: "Functions".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/webhooks"),
            path: format!("{base}/admin/{org}/{workspace}/webhooks"),
            icon: "ri-webhook-line".to_string(),
            label: "Webhooks".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/config/versions"),
            path: format!("{base}/admin/{org}/{workspace}/config/versions"),
            icon: "ri-camera-lens-line".to_string(),
            label: "Config Versions".to_string(),
        },
        AppRoute {
            key: format!("{base}/admin/{org}/{workspace}/audit-log"),
            path: format!("{base}/admin/{org}/{workspace}/audit-log"),
            icon: "ri-file-list-3-line".to_string(),
            label: "Audit Log".to_string(),
        },
    ];

    let authz_route = vec![AppRoute {
        key: format!("{base}/admin/{org}/{workspace}/authz"),
        path: format!("{base}/admin/{org}/{workspace}/authz"),
        icon: "ri-lock-2-line".to_string(),
        label: "Authorization Settings".to_string(),
    }];

    [Some(default_routes), envs.auth_z.then_some(authz_route)]
        .into_iter()
        .flatten()
        .flatten()
        .collect()
}

#[component]
pub fn WorkspaceSelector(
    workspace_resource: Resource<String, PaginatedResponse<WorkspaceResponse>>,
    #[prop(into)] app_routes: Signal<Vec<AppRoute>>,
) -> impl IntoView {
    let workspace = use_context::<Signal<Workspace>>().unwrap();
    let client_side_ready = use_client_side_ready();

    let base = use_url_base();
    let route_context = use_route();
    let location = use_location();
    let workspace_path_template = Signal::derive(move || {
        let curr_path = location.pathname.get();
        let current_tap_path = app_routes
            .get_untracked()
            .iter()
            .find_map(|r| curr_path.starts_with(&r.path).then_some(r.path.clone()))
            .unwrap_or(curr_path.clone());

        let resolved_path = route_context.path();
        let original_path = format!("{base}{}", route_context.original_path());
        let redirect_workspace =
            std::iter::zip(original_path.split('/'), resolved_path.split('/'))
                .map(|(o_token, r_token)| match o_token {
                    ":workspace" => ":workspace",
                    _ => r_token,
                })
                .map(String::from)
                .collect::<Vec<_>>()
                .join("/");

        current_tap_path.replace(&resolved_path, &redirect_workspace)
    });

    let search_term_rws = RwSignal::new(String::new());

    let node_ref = create_node_ref::<html::Input>();

    view! {
        <Suspense fallback=move || {
            view! { <Skeleton variant=SkeletonVariant::Block style_class="h-10" /> }
        }>
            <div class="dropdown workspace-picker">
                <label
                    tabindex="0"
                    class="workspace-toggle"
                    title=move || workspace.get().0
                    on:click:undelegated=move |_| {
                        if let Some(element) = node_ref.get() {
                            let _ = element.focus();
                        }
                    }
                >
                    <i class="ri-briefcase-line" aria-hidden="true" />
                    <span class="truncate">{move || workspace.get().0}</span>
                    <i class="ri-expand-up-down-line ml-auto" aria-hidden="true" />
                </label>
                <ul
                    tabindex="0"
                    class="dropdown-content menu z-[1000] max-h-96 p-2 flex-nowrap bg-base-100 rounded-box overflow-y-auto"
                >
                    <Show when=move || *client_side_ready.get()>
                        <label class="input input-bordered mb-3 flex items-center gap-2 h-10">
                            <i class="ri-search-line"></i>
                            <input
                                type="text"
                                class="min-w-0 grow"
                                placeholder="Search"
                                ref_=node_ref
                                value=search_term_rws.get_untracked()
                                on:input=move |ev| search_term_rws.set(event_target_value(&ev))
                            />
                        </label>
                    </Show>
                    {move || {
                        let workspaces = workspace_resource
                            .with(|r| r.as_ref().map(|r| r.data.clone()).unwrap_or_default())
                            .into_iter()
                            .filter_map(|workspace| {
                                workspace
                                    .workspace_name
                                    .starts_with(search_term_rws.get().as_str())
                                    .then_some(workspace.workspace_name)
                            })
                            .collect::<Vec<_>>();
                        match workspaces.is_empty() {
                            false => {
                                workspaces
                                    .into_iter()
                                    .map(move |option| {
                                        let redirect_url = workspace_path_template
                                            .get()
                                            .replace(":workspace", &option);
                                        let selected = workspace.get_untracked().0 == option;
                                        let disable_class = if selected {
                                            "pointer-events-none cursor-default"
                                        } else {
                                            ""
                                        };

                                        view! {
                                            <li class=format!("w-full {disable_class}")>
                                                <A class="w-full flex justify-between" href=redirect_url>
                                                    {option}
                                                    <Show when=move || selected>
                                                        <i class="ri-check-line" />
                                                    </Show>
                                                </A>
                                            </li>
                                        }
                                    })
                                    .collect_view()
                            }
                            true => {
                                view! { <option disabled=true>{"Loading..."}</option> }.into_view()
                            }
                        }
                    }}
                </ul>
            </div>
        </Suspense>
    }
}

#[component]
fn NavComponent(
    #[prop(optional)] workspace_resource: Option<
        Resource<String, PaginatedResponse<WorkspaceResponse>>,
    >,
    app_routes: Signal<Vec<AppRoute>>,
) -> impl IntoView {
    let nav = expect_context::<Navigation>();
    let location = use_location();
    let close_menu = move || {
        if nav.mobile_open.get_untracked() {
            nav.mobile_open.set(false);
            if let Some(trigger) = nav.trigger.get_untracked() {
                let _ = trigger.focus();
            }
        }
    };
    let close = move |_| close_menu();
    #[cfg(not(feature = "ssr"))]
    let dismiss = nav.dismiss;

    view! {
        <Show when=move || nav.mobile_open.get()>
            <button type="button" class="nav-backdrop" tabindex="-1" aria-label="Close navigation" on:click=close />
        </Show>
        <nav
            id="navigation"
            aria-label="Main"
            class="sidebar"
            class:collapsed=move || nav.collapsed.get()
            class:open=move || nav.mobile_open.get()
            on:keydown=move |ev| {
                if ev.key() == "Escape" {
                    close_menu();
                }
            }
        >
            <div class="sidebar-head">
                <Brand />
                <button
                    type="button"
                    class="icon-button desktop-menu"
                    aria-label="Toggle navigation"
                    title="Toggle navigation"
                    aria-expanded=move || (!nav.collapsed.get()).to_string()
                    on:click=move |_| nav.collapsed.update(|value| *value = !*value)
                >
                    <i class="ri-layout-left-line" aria-hidden="true" />
                </button>
                <button
                    type="button"
                    ref_=dismiss
                    class="icon-button mobile-menu"
                    aria-label="Close navigation"
                    on:click=close
                >
                    <i class="ri-close-line" aria-hidden="true" />
                </button>
            </div>
            {workspace_resource.map(|resource| {
                view! { <WorkspaceSelector workspace_resource=resource app_routes /> }
            })}
            <ul class="nav-list">
                {move || {
                    let pathname = location.pathname.get();
                    app_routes.get().into_iter().map(|route| {
                        let active = pathname == route.path
                            || pathname.starts_with(&format!("{}/", route.path));
                        let label = route.label.clone();
                        let section = match route.label.as_str() {
                            "Experiments" => Some("Experimentation"),
                            "Dimensions" => Some("Configuration"),
                            "Config Versions" => Some("History"),
                            _ => None,
                        };
                        view! {
                            <li>
                                {section.map(|label| view! { <div class="nav-section">{label}</div> })}
                                <A
                                    href=route.path
                                    class=if active { "active" } else { "" }
                                    attr:title=label.clone()
                                    attr:aria-label=label
                                    on:click=close
                                >
                                    <i class=route.icon aria-hidden="true" />
                                    <span>{route.label}</span>
                                </A>
                            </li>
                        }
                    }).collect_view()
                }}
            </ul>
        </nav>
    }
}

#[component]
pub fn SideNav(
    workspace_resource: Resource<String, PaginatedResponse<WorkspaceResponse>>,
) -> impl IntoView {
    let workspace = use_context::<Signal<Workspace>>().unwrap();
    let org = use_context::<Signal<OrganisationId>>().unwrap();
    let app_routes =
        Signal::derive(move || create_routes(&org.get().0, &workspace.get().0));

    view! { <NavComponent workspace_resource app_routes /> }
}

#[component]
pub fn OrgSideNav() -> impl IntoView {
    let org = use_context::<Signal<OrganisationId>>().unwrap();
    let app_routes = Signal::derive(move || create_org_routes(&org.get().0));

    view! { <NavComponent app_routes /> }
}
