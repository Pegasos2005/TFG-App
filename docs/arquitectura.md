# Arquitectura

Cómo está construida la aplicación y por qué. Documento vivo: se actualiza cuando cambia la estructura.

## Visión general

```mermaid
flowchart LR
    subgraph Cliente
        PWA["PWA Angular<br/>(móvil y PC)"]
    end
    subgraph Servidor["Servidor (Docker Compose)"]
        API["Backend Rust<br/>(binario rehab)"]
        DB[("PostgreSQL")]
    end
    PWA -- "HTTP /api (JSON)" --> API
    API -- "SQL (SQLx)" --> DB
```

- **Frontend:** Angular como PWA. Se instala en el móvil como una app y recibe notificaciones push.
- **Backend:** API HTTP en Rust (Axum), con arquitectura hexagonal.
- **Base de datos:** PostgreSQL. Las fechas con hora se guardan en UTC.

## Backend: arquitectura hexagonal

La idea central: **el negocio no depende de la tecnología**. Las reglas (plazas, sesiones, aprobaciones…) viven en el dominio y no saben nada de HTTP ni de SQL. Lo que el dominio necesita del exterior lo pide mediante **puertos**: *traits* de Rust, el equivalente a una interfaz de Java. Los **adaptadores** implementan esos puertos con una tecnología concreta.

```mermaid
flowchart TB
    app["<b>rehab</b> (app)<br/>configuración, conexión de piezas, arranque"]
    adapters["<b>rehab-adapters</b><br/>HTTP (Axum), PostgreSQL (SQLx),<br/>ficheros, push, PDF"]
    application["<b>rehab-application</b><br/>casos de uso"]
    domain["<b>rehab-domain</b><br/>entidades, reglas, puertos (traits)"]

    app --> adapters
    app --> application
    adapters --> application
    adapters --> domain
    application --> domain
```

Las flechas son dependencias y **solo apuntan hacia dentro**, hacia el dominio. No es una convención que haya que vigilar: el `Cargo.toml` de `rehab-domain` no declara Axum ni SQLx, así que si alguien intenta usarlos en el dominio **el código no compila**. En Spring haría falta una herramienta aparte (por ejemplo ArchUnit) para comprobarlo con tests.

### Los crates

| Crate | Carpeta | Contiene | No contiene |
|---|---|---|---|
| `rehab-domain` | `crates/domain` | Entidades, reglas de negocio, errores de negocio y puertos (*traits*) | Nada de I/O: ni HTTP, ni base de datos, ni ficheros |
| `rehab-application` | `crates/application` | Casos de uso que orquestan el dominio a través de los puertos | Detalles de ninguna tecnología |
| `rehab-adapters` | `crates/adapters` | Un módulo por tecnología: `http` (Axum), `postgres` (SQLx); más adelante ficheros, push y PDF | Reglas de negocio |
| `rehab` | `crates/app` | `main`: lee la configuración, conecta a la base de datos, aplica migraciones y arranca el servidor | Lógica propia |

Un *crate* es la unidad de compilación de Rust, parecido a un módulo Maven. Los cuatro forman un *workspace* (`backend/Cargo.toml`), como un `pom.xml` padre multimódulo. Las versiones de las librerías se declaran una sola vez en `[workspace.dependencies]`. El código `unsafe` está prohibido en todo el workspace.

### Recorrido de una petición

Así funcionará un caso de uso real, por ejemplo apuntar a un paciente en un plan:

```mermaid
sequenceDiagram
    participant F as Frontend
    participant H as Handler HTTP<br/>(adapters::http)
    participant U as Caso de uso<br/>(application)
    participant D as Dominio<br/>(domain)
    participant R as Repositorio PostgreSQL<br/>(adapters::postgres)
    F->>H: POST /api/... (JSON)
    H->>U: llama al caso de uso con datos ya validados
    U->>R: pide datos a través de un puerto (trait)
    R-->>U: entidades del dominio
    U->>D: aplica las reglas (¿quedan plazas?)
    U->>R: guarda el resultado a través del puerto
    U-->>H: resultado o error de negocio
    H-->>F: JSON (2xx) o error con código (4xx/5xx)
```

Hoy solo existe `GET /api/health`. Es una comprobación de infraestructura, así que consulta la base de datos directamente desde el adaptador:

| Situación | Respuesta |
|---|---|
| Todo bien | `200 {"status":"ok","database":"ok"}` |
| La base de datos no responde | `503 {"status":"degraded","database":"unavailable"}` |

### Errores

Todas las respuestas de error de la API tienen el mismo formato (`adapters/src/http/error.rs`):

```json
{ "error": { "code": "conflict", "message": "no seats left" } }
```

- `code` es estable y **es lo que el frontend traduce** a sueco o a español. El backend nunca envía textos para el usuario.
- `message` es una pista técnica en inglés, solo para depurar.
- Los errores internos (500) **no revelan detalles**: el cliente recibe solo `internal` y la causa real queda en el log, porque podría contener datos personales.
- Las rutas desconocidas bajo `/api` responden 404 con este mismo formato.

En Rust no hay excepciones: una función que puede fallar devuelve `Result`, y el operador `?` propaga el error. Las conversiones `From` permiten que `?` transforme, por ejemplo, un `sqlx::Error` en `ApiError` de forma automática.

### Configuración

Por variables de entorno. En desarrollo se leen de `.env` (ver `.env.example`); en producción las pone Docker.

| Variable | Obligatoria | Por defecto | Uso |
|---|---|---|---|
| `DATABASE_URL` | Sí | — | Conexión a PostgreSQL |
| `BIND_ADDR` | No | `127.0.0.1:8080` | Dirección y puerto del servidor |
| `RUST_LOG` | No | `info,tower_http=debug` | Nivel de log, por módulo |
| `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` | Sí (Docker) | — | Credenciales con las que se crea la base de datos |

Al arrancar, el backend conecta con la base de datos y aplica las migraciones pendientes (`backend/migrations`). Las migraciones van dentro del binario al compilar. Si no hay base de datos, el programa termina con un mensaje claro en lugar de arrancar a medias. Al recibir Ctrl+C o `docker stop`, deja de aceptar conexiones y termina las peticiones en curso.

## Frontend

```
frontend/
  public/
    i18n/            sv.json, es.json: textos de la interfaz
    branding/        todo lo propio de la marca (ver "Marca blanca")
  src/app/
    core/            servicios sin interfaz: api/, i18n/, branding/
    layout/          piezas de la estructura: indicador de API, selector de idioma
    app.*            componente raíz: cabecera y contenido
  src/testing/       utilidades compartidas por los tests
```

- Componentes *standalone* y *signals*, sin `zone.js`. Las plantillas usan `@if` y `@for`.
- **Servicios tipados** para la API: cada respuesta del backend tiene su `interface` en TypeScript (por ejemplo `HealthResponse`).
- En desarrollo, `npm start` sirve en `localhost:4200` y un proxy (`proxy.conf.json`) envía `/api` al backend en `localhost:8080`.
- **Arranque:** antes de pintar la primera pantalla se aplican el idioma y la marca (`provideAppInitializer`). Así nunca aparece un instante en el idioma o la marca equivocados.

### Idiomas (Transloco)

- Ningún texto de la interfaz va escrito en los componentes: todos son claves (`apiStatus.ok`) que se buscan en `public/i18n/<idioma>.json`.
- Sueco por defecto. El selector cambia el idioma al momento, sin recargar, y la elección se recuerda en el navegador.
- Solo se descarga el fichero del idioma activo.

## Marca blanca

El código público es genérico ("Rehab"). Cada despliegue pone su marca sustituyendo **una sola carpeta**, `public/branding/`, sin tocar el código:

| Fichero | Para qué |
|---|---|
| `config.json` | Nombre y colores (`primary`, `onPrimary`, `accent`), que se aplican como variables CSS `--brand-*` |
| `logo.svg` | Logo de la cabecera |
| `icon.svg` | Origen de los iconos de la PWA y del favicon |
| `icons/`, `favicon.ico` | Iconos generados a partir de `icon.svg` |
| `manifest.webmanifest` | Nombre e iconos de la app instalada |

Si `config.json` no carga, la app usa los valores por defecto y sigue funcionando.

**Detalle importante del *service worker*.** El *service worker* de Angular guarda una huella (*hash*) de cada fichero al compilar y rechaza los que no coinciden. Como cada despliegue sustituye `branding/` por la suya, esa carpeta **está excluida de la verificación**: se pide primero a la red y, sin conexión, se usa la última copia guardada (`dataGroups` en `ngsw-config.json`). El resto de la app, incluidas las traducciones, se guarda al instalar para funcionar sin conexión. El *service worker* solo actúa en la compilación de producción.

Más detalles sobre el repositorio privado de despliegue en la sección "Marca blanca y despliegue" de `requisitos.md`.

## Tests

| Dónde | Qué | Cómo se ejecuta |
|---|---|---|
| Backend, dentro de cada fichero (`#[cfg(test)] mod tests`) | Tests unitarios de una pieza, que pueden ver sus partes privadas | `cargo test` |
| Backend, `crates/*/tests/` | Tests de integración: el crate visto desde fuera. El router se prueba en memoria (sin abrir puertos), y `#[sqlx::test]` crea una base de datos temporal para cada test | `docker compose up -d` y `cargo test` |
| Frontend, `*.spec.ts` junto a cada fichero | Servicios y componentes con Vitest. Las llamadas HTTP se simulan con `HttpTestingController` | `npm test` |

## Integración continua

`.github/workflows/ci.yml` se ejecuta en cada *push*, con dos trabajos en paralelo:

- **backend:** levanta PostgreSQL y ejecuta `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test`.
- **frontend:** `npm ci`, lint, formato, tests y compilación de producción.

La versión de Rust la fija `backend/rust-toolchain.toml` y la de Node `frontend/.nvmrc`, así que el CI compila con las mismas que el entorno local.
