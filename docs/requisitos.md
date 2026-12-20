# Requisitos V1

Resumen vivo de lo hablado con la empresa (diciembre de 2026). Lo marcado **(pendiente de confirmar)** está abierto; ver `dudas.md`.

## Contexto

- Empresa de rehabilitación con un solo centro. Clientes de Suecia a través de ~7 empresas con contrato (lista casi fija).
- Las empresas no tienen cupo propio: piden plazas mientras haya hueco.
- Usuarios: admin, ~5 fisios, ~5 recepcionistas, hasta ~100 pacientes a la vez.
- PWA para móvil y ordenador, todos los SO. Empleados en PC por URL.
- Idiomas: selector sueco/español. Más idiomas: **(pendiente de confirmar)**.
- Zona horaria del centro: Canarias (`Atlantic/Canary`). Todo se guarda en UTC. Horas del centro (llegadas, sesiones, eventos) en hora canaria; marcas de tiempo de mensajes en la hora local del dispositivo del paciente.
- Hoy los datos están en Excel. Importarlos (script CSV a BD) queda **fuera de la V1**; se hará solo si sobra tiempo.

## Roles

| Rol | Puede |
|---|---|
| Admin | Todo lo que puede recepción, más un apartado para gestionar empleados (alta, rol, reinicio del 2FA) y ver el registro de actividad. |
| Recepción | Ver y editar todo salvo perfiles de empleados. Alta de pacientes. Ver ocupación de sesiones y nº de pacientes por plan. Apuntar estado y fecha de aprobación de la ficha (psicólogo y fisio). Enviar mensajes. |
| Fisio | Ver sesiones, planes y clientes. Ver parte de los datos del cliente, sin editarlos (campos exactos **pendientes de confirmar**). Crear planes de ejercicios en PDF. Enviar mensajes. |
| Paciente | Iniciar sesión. Ver la información de su estancia (mensajes con vuelos, hotel, eventos), sus planes en PDF y su perfil. |

- Cada empleado tiene cuenta propia (auditoría de quién hace qué).
- Cada persona tiene un único rol.
- No hay rol de psicólogo: recepción le manda los datos por fuera y apunta si acepta o deniega.

## Sesiones y planes

- Una **sesión** es una semana de miércoles a martes.
- Cada sesión tiene **planes**, cada uno con un nº de plazas. Las plazas cambian cada ~2 meses según el personal, y las reservas se hacen con meses de antelación.
- Un plan es solo un nombre para clasificar clientes. Nombres reales **(pendientes de confirmar)**; en desarrollo se usan 8 planes inventados.
- Un paciente pertenece a un único plan durante toda su estancia (provisional, duda 16). Puede quedarse varias semanas (fechaEntrada / fechaSalida).
- Un paciente ocupa una plaza en cada sesión en la que esté al menos un día, aunque sea uno solo (provisional, duda 14). Lo normal es salir el martes; si sale el miércoles, ese día cuenta y ocupa plaza toda la semana nueva.
- Un paciente pendiente de aprobación ya ocupa plaza. Si se deniega, se borra su ficha y la plaza queda libre (provisional, dudas 17 y 18).
- **Nunca se supera el límite de plazas** (como un hotel lleno): recepción ofrece otras semanas.

### Capacidad de plazas con vigencia por fechas (decidido)

En lugar de una plantilla semanal, la capacidad se define por tramos de fechas:

- Regla: "desde la fecha X, el plan Y tiene N plazas" (opcionalmente hasta una fecha Z).
- Cada semana usa la capacidad vigente en su miércoles de inicio. Las sesiones no hace falta crearlas a mano: existen para cualquier semana y su capacidad se calcula.
- Si entra un fisio nuevo dentro de 2 meses, recepción/admin añade una regla "desde esa fecha, N+X plazas" y todas las semanas futuras desde ahí se amplían. Se puede hacer con meses de antelación.
- Se puede ajustar una semana concreta (excepción puntual, p. ej. festivo o baja) sin tocar las demás.
- Si al reducir plazas una semana ya tiene más pacientes que la nueva capacidad, el sistema lo avisa y no deja guardar hasta resolverlo.

Modelo orientativo: tabla `plan_capacity(plan_id, valid_from, valid_to null, seats)` y tabla `session_capacity_override(plan_id, week_start, seats)`. La capacidad de una semana es la excepción si existe; si no, la regla vigente.

## Cuentas y seguridad

- Recepción crea la cuenta del paciente semanas antes de su llegada. El paciente recibe un **enlace de invitación de un solo uso** y crea su contraseña (decidido).
- **2FA obligatorio.**
  - Empleados: TOTP con app Authenticator (Microsoft o Google). Nunca email ni SMS.
    - Si un empleado pierde el móvil, el admin le reinicia el TOTP y lo vuelve a configurar al entrar.
    - El admin tiene además códigos de recuperación de un solo uso, por si es él quien lo pierde.
  - Pacientes (decidido):
    - Al activar la cuenta con la invitación, el paciente crea su contraseña y registra una passkey (huella/Face ID del móvil).
    - Inicio de sesión habitual: passkey (o contraseña + passkey).
    - Recuperación por SMS al teléfono de su ficha: cambio de contraseña olvidada o móvil perdido (registrar passkey nueva). En V1 no se añaden más comprobaciones (decidido).
    - El coste de los SMS lo paga la empresa. Proveedor sugerido: 46elks (sueco) **(pendiente de confirmar)**.

## Mensajería (núcleo de la parte del paciente)

Objetivo: sustituir los correos que hoy reciben los pacientes (eventos, hotel, vuelos, PDF del plan, comidas) por mensajes en la app.

- Vuelos, hotel y eventos **no se modelan** como entidades: recepción escribe a mano un mensaje con los datos.
- V1:
  - Solo de empleado a paciente, sin respuesta.
  - Individuales (sin grupos), sin categorías, sin envíos programados.
  - Pueden llevar PDFs adjuntos.
  - Escritos a mano en sueco, sin traducción.
  - Pueden enviarlos recepción y fisios.
- **Aviso push** al paciente por cada mensaje nuevo. **Nunca por correo.**
- En iPhone los avisos push solo funcionan con la PWA instalada en la pantalla de inicio. La activación de la cuenta incluye una guía para instalarla, y recepción ve qué pacientes no tienen los avisos activos.
- Es una primera versión; la empresa aún no sabe bien qué quiere y se iterará. Funciones extra de mensajería cuentan poco para el TFG.

## Plan de ejercicios (PDF)

- Sustituye una app obsoleta (cajas de texto sin diseño). Hay libertad de diseño.
- Ejercicios escritos desde cero (sin biblioteca de ejercicios). **Solo fotos**, sin vídeo, en V1.
- Fotos hechas con la cámara del móvil/tablet desde la app, o subidas después a mano.
- Contenido del PDF, en sueco: logo, nombre del paciente, fecha, nombre del fisio; y por ejercicio título, descripción, series, repeticiones y foto.
- Un paciente puede tener varios planes; los anteriores se conservan.
- Se guardan en el perfil del paciente (el fisio accede siempre). El paciente le dice en persona al fisio si quiere recibirlo en el móvil; si es así, el fisio se lo envía. El paciente puede descargarlos antes de que se borre su cuenta.

## Retención de datos

- Tras la estancia se borran PDFs, fotos/vídeos, recomendaciones y mensajes. Plazo exacto **(pendiente de confirmar)**.
- El perfil y los datos médicos se conservan. Plazo mínimo 10 años; el autor querría "para siempre", pero el RGPD no lo permite sin justificación: **(pendiente de confirmar** con el responsable de protección de datos de la empresa).

## Marca blanca y despliegue (decidido)

El código del TFG es público, libre y genérico: no contiene el nombre, el logo ni ningún dato de la empresa. La empresa recibe la app como un despliegue con su marca.

- **Repositorio público (`rehab`):** todo el código, con una marca genérica por defecto ("Rehab", logo de ejemplo, colores neutros).
- **La marca entra por configuración, nunca por código:**
  - Frontend: al arrancar lee `branding/config.json` (nombre, colores…) y usa el logo, los iconos de la PWA y el favicon de la misma carpeta.
  - Backend: lo que necesite de la marca (nombre y logo del PDF, remitente de las invitaciones) lo lee de variables de entorno `BRAND_*`, con valores genéricos por defecto.
- **Repositorio privado de despliegue (más adelante, fuera del TFG):** sin código. Solo `docker-compose.yml` que usa las imágenes Docker versionadas del repositorio público, la carpeta `branding/` real (que se monta encima de la genérica) y la documentación de despliegue. Los secretos (`.env`) solo viven en el servidor.
- Actualizar la empresa a una versión nueva consiste en cambiar el número de versión de las imágenes en el repositorio privado.


- Docker Compose (decidido).
- VPS en la UE; proveedor **(pendiente de confirmar)**. Opciones barajadas: OVH, Hetzner, AWS Lightsail Frankfurt. Para empezar basta 1 vCPU / 2 GB.
- Dominio: un subdominio del dominio de la empresa **(pendiente de confirmar)**.
- Email transaccional (solo para invitaciones y similares, nunca avisos de mensajes): proveedor **(pendiente de confirmar)**.
