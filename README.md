# Venator

**Portal de clientes de una tienda ficticia.** Es el sitio donde un cliente entra para seguir sus
pedidos, revisar sus boletas, cambiar su plan y actualizar sus datos.

Es un proyecto de portafolio, creado para explorar el funcionamiento de **Rust** en un producto
completo. La tienda no existe y todos los datos son inventados.

### 👉 [Probar la demo en vivo](https://venator.testarossa.cl)

Sin registro ni contraseña: se elige un perfil de ejemplo y se entra.

![Pantalla de inicio de Venator, con el pedido en camino y el resumen de la cuenta](capturas/inicio.png)

## Qué se puede hacer

### Entrar con un clic
No hay que registrarse ni inventar una contraseña. Se elige uno de tres clientes de ejemplo, cada
uno con una situación distinta, y listo.

![Pantalla de entrada con tres perfiles de ejemplo](capturas/acceso.png)

### Seguir un pedido
Cada compra muestra sus productos, el total pagado, la dirección de entrega y en qué etapa va el
envío.

![Detalle de un pedido con sus productos y el seguimiento del envío](capturas/pedido.png)

### Comparar y cambiar de plan
Los tres planes se ven lado a lado, con lo que incluye cada uno y cuánto más o menos se pagaría. Se
puede cambiar, cancelar y reactivar.

![Comparación de los planes Gratis, Premium y Ultra](capturas/suscripcion.png)

### Revisar los cobros
Las boletas se filtran, se descargan en PDF o se exportan a una planilla. Si un cobro falló, se puede
reintentar. Ningún pago es real.

![Lista de boletas con su estado y opción de descarga](capturas/facturacion.png)

### Mantener los datos al día
Datos de contacto, direcciones de despacho y preferencias de avisos.

![Formulario de datos personales y direcciones](capturas/cuenta.png)

### Usarlo desde el teléfono
Todas las pantallas se adaptan al celular.

<p>
  <img src="capturas/movil-inicio.png" width="30%" alt="Inicio en el teléfono" />
  <img src="capturas/movil-pedido.png" width="30%" alt="Detalle de un pedido en el teléfono" />
  <img src="capturas/movil-suscripcion.png" width="30%" alt="Suscripción en el teléfono" />
</p>

## Qué demuestra este proyecto

- **Un producto completo**, no solo pantallas: diseño, lógica de negocio y base de datos trabajando
  juntos.
- **Cuidado por quien lo prueba**: cada visitante recibe su propia copia de los datos. Puede cambiar
  lo que quiera sin afectar a nadie y volver a empezar cuando lo desee.
- **Atención al detalle**: mensajes claros cuando algo falla, confirmación antes de las acciones
  importantes y una identidad visual propia.
- **Pruebas automáticas** que recorren las acciones principales y comprueban que los datos de
  ejemplo no se alteren.

## Con qué está hecho

Todo el proyecto está escrito en **Rust**, tanto lo que se ve en el navegador (Leptos) como el
servidor (axum). Los datos se guardan en **PostgreSQL** y los estilos usan **Tailwind CSS**.

## Probarlo en tu computador

Los pasos están en **[INSTRUCCIONES.md](INSTRUCCIONES.md)**.

---

Hecho por [Ian Cicarelli](https://github.com/iancicarelli).
