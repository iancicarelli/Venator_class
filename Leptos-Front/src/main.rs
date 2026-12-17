mod api;
mod app;
mod componentes;
mod formato;
mod navegacion;
mod paginas;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
