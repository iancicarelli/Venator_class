//! Sección "Autogestión": lo que el cliente puede cambiar por su cuenta.
//! Solo visual: ningún formulario guarda nada todavía.

use leptos::prelude::*;

use crate::componentes::icono::{Glifo, Icono};
use crate::componentes::ui::{
    Aviso, Campo, Dato, Encabezado, Etiqueta, IndiceSeccion, Tarjeta, Tono,
};
use crate::demo;
use crate::navegacion::AUTOGESTION;

#[component]
pub fn AutogestionIndice() -> impl IntoView {
    view! {
        <IndiceSeccion
            seccion=&AUTOGESTION
            detalle="Administra tu servicio y tu cuenta sin llamar a soporte."
        />
    }
}

#[component]
pub fn MiWifi() -> impl IntoView {
    view! {
        <Encabezado
            titulo="Mi WiFi"
            detalle="Cambia el nombre y la clave de tu red."
            volver=&AUTOGESTION
        />

        <div class="grid gap-4 md:grid-cols-[1.4fr_1fr]">
            <Tarjeta>
                <form class="flex flex-col gap-4" on:submit=|ev| ev.prevent_default()>
                    <Campo id="wifi-red" etiqueta="Nombre de la red" valor=demo::WIFI_RED/>
                    <Campo
                        id="wifi-clave"
                        etiqueta="Clave nueva"
                        tipo="password"
                        ayuda="Mínimo 8 caracteres. Evita tu RUT o tu dirección."
                        autocompletar="new-password"
                    />
                    <Campo
                        id="wifi-repetir"
                        etiqueta="Repite la clave"
                        tipo="password"
                        autocompletar="new-password"
                    />
                    <div>
                        <button type="submit" class="btn btn-primary">
                            "Guardar cambios"
                        </button>
                    </div>
                </form>
            </Tarjeta>

            <Aviso>
                "Al guardar, todos tus dispositivos se desconectarán y tendrás que volver a conectarlos con la clave nueva."
            </Aviso>
        </div>
    }
}

#[component]
pub fn ReiniciarRouter() -> impl IntoView {
    view! {
        <Encabezado
            titulo="Reiniciar router"
            detalle="Un reinicio soluciona la mayoría de los problemas de conexión."
            volver=&AUTOGESTION
        />

        <Tarjeta>
            <div class="flex items-start gap-4">
                <span class="flex size-11 shrink-0 items-center justify-center rounded-xl bg-secondary/15 text-secondary">
                    <Icono glifo=Glifo::Router/>
                </span>
                <div class="min-w-0 flex-1">
                    <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
                        <h2 class="text-lg font-bold">"Tu router"</h2>
                        <Etiqueta texto="En línea" tono=Tono::Exito/>
                    </div>
                    <dl class="mt-4 grid gap-4 sm:grid-cols-3">
                        <Dato etiqueta="Modelo" valor=demo::ROUTER_MODELO/>
                        <Dato etiqueta="Encendido hace" valor=demo::ROUTER_ENCENDIDO/>
                        <Dato etiqueta="Dirección" valor=demo::DIRECCION/>
                    </dl>
                </div>
            </div>

            <div class="mt-6 flex flex-col gap-4 border-t border-line pt-5 sm:flex-row sm:items-center sm:justify-between">
                <p class="text-sm text-muted">
                    "Tu conexión se interrumpirá por unos 2 minutos mientras el equipo vuelve a encender."
                </p>
                <button type="button" class="btn btn-primary">
                    "Reiniciar ahora"
                </button>
            </div>
        </Tarjeta>
    }
}

#[component]
pub fn MisDatos() -> impl IntoView {
    view! {
        <Encabezado
            titulo="Mis datos"
            detalle="La información de contacto que tenemos registrada."
            volver=&AUTOGESTION
        />

        <Tarjeta>
            <dl class="grid gap-5 sm:grid-cols-2">
                <Dato etiqueta="Nombre" valor=demo::NOMBRE/>
                <Dato etiqueta="RUT" valor=demo::RUT/>
                <Dato etiqueta="Correo" valor=demo::EMAIL/>
                <Dato etiqueta="Teléfono" valor=demo::TELEFONO/>
                <Dato etiqueta="Dirección de instalación" valor=demo::DIRECCION/>
                <Dato etiqueta="N° de cliente" valor=demo::NUMERO_CLIENTE/>
            </dl>
        </Tarjeta>

        <div class="mt-4">
            <Aviso>
                "Para corregir tu correo o tu teléfono, contacta a soporte: por seguridad no se pueden modificar desde el portal."
            </Aviso>
        </div>
    }
}

#[component]
pub fn ClavePortal() -> impl IntoView {
    view! {
        <Encabezado
            titulo="Clave del portal"
            detalle="La clave con la que ingresas a este portal."
            volver=&AUTOGESTION
        />

        <Tarjeta class="max-w-xl">
            <form class="flex flex-col gap-4" on:submit=|ev| ev.prevent_default()>
                <Campo
                    id="clave-actual"
                    etiqueta="Clave actual"
                    tipo="password"
                    autocompletar="current-password"
                />
                <Campo
                    id="clave-nueva"
                    etiqueta="Clave nueva"
                    tipo="password"
                    ayuda="Mínimo 8 caracteres."
                    autocompletar="new-password"
                />
                <Campo
                    id="clave-repetir"
                    etiqueta="Repite la clave nueva"
                    tipo="password"
                    autocompletar="new-password"
                />
                <div>
                    <button type="submit" class="btn btn-primary">
                        "Cambiar clave"
                    </button>
                </div>
            </form>
        </Tarjeta>
    }
}
