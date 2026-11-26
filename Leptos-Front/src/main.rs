mod app;
mod componentes;
mod demo;
mod navegacion;
mod paginas;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
