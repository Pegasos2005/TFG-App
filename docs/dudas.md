# Dudas abiertas

Registro único de dudas: las que ya había con la empresa y las que vayan surgiendo durante el desarrollo.

**Cómo usarlo:**
- Si al desarrollar surge algo que solo puede decidir la empresa, o el autor, añádelo al final de "Abiertas" con el siguiente número, la fecha y a quién hay que preguntar. No inventes la respuesta: deja el código preparado para cambiarlo fácilmente y marca el punto con un `// TODO(duda-N)`.
- Mientras una duda siga abierta, no construyas nada que dependa de ella sin avisar al autor.
- Cuando llegue la respuesta, mueve la duda a "Resueltas" con la respuesta y la fecha, y actualiza el resto de `docs/` en el mismo cambio. Busca y resuelve sus `TODO(duda-N)`.

## Abiertas

| Nº | Fecha | Para | Duda | Notas |
|---|---|---|---|---|
| 2 | 2026-12-16 | Empresa | Nombres reales de los planes. | En los datos de prueba se usan 8 planes inventados. |
| 3 | 2026-12-16 | Empresa | ¿Más idiomas aparte de sueco y español? | |
| 5 | 2026-12-16 | Empresa | ¿Cuánto tiempo tras la estancia se borran PDFs, fotos y mensajes? | |
| 6 | 2026-12-16 | Empresa (protección de datos) | Plazo de conservación de los datos médicos. | Mín. 10 años; el RGPD no permite "para siempre" sin justificación. |
| 7 | 2026-12-16 | Empresa | Qué campos exactos del paciente puede ver el fisio. | Provisional en `modelo-paciente.md`. |
| 8 | 2026-12-16 | Empresa | Qué cambios quieren respecto a su web como referencia de diseño. | |
| 9 | 2026-12-16 | Empresa | ¿Tienen proveedor de hosting? Si no, ¿aceptan pagar un VPS en la UE? | Opciones: OVH, Hetzner, Lightsail Frankfurt. |
| 12 | 2026-12-16 | Autor / empresa | Proveedores de SMS (46elks propuesto) y de email transaccional. | |
| 14 | 2026-12-19 | Empresa | ¿Qué días entran y salen los pacientes? | Parece que pueden llegar en jueves; se puede registrar como miércoles. Provisional: un paciente ocupa la semana entera en cada sesión en la que esté al menos un día. Lo normal es salir el martes; si sale el miércoles, ese día cuenta y ocupa plaza toda la semana nueva. |
| 15 | 2026-12-19 | Empresa | ¿Un paciente puede tener varias estancias? | Provisional: no, una ficha = una estancia. |
| 16 | 2026-12-19 | Empresa | ¿Un paciente puede cambiar de plan a mitad de estancia? | Provisional: no. |
| 17 | 2026-12-19 | Empresa | ¿Ocupa plaza un paciente pendiente de aprobación? | Provisional: sí. Si se deniega, se borra la ficha y se libera la plaza. |
| 18 | 2026-12-19 | Empresa | ¿Interesa un registro de pacientes denegados, para no tener que reevaluar a alguien que vuelve a pedir plaza a los 2 meses? | No en V1. Habría que valorar el impacto RGPD de guardar datos de alguien denegado. |
| 19 | 2026-12-19 | Tutor | Idioma del README y licencia del repositorio. | El código será libre y de uso libre; falta elegir la licencia (MIT, Apache-2.0…). Provisional: README en español, MIT. |
| 20 | 2026-12-19 | Tutor | ¿Hay algún estándar para el flujo de git (ramas, pull requests o merge local)? | Provisional: una rama por bloque de trabajo, numerada por orden (`01-hexagonal-architecture`, `02-...`), merge local `--no-ff` en `main` y las ramas no se borran, para conservar el historial. |
| 21 | 2026-12-20 | Empresa | ¿Se puede mencionar el nombre de la empresa en el repositorio público? | Provisional: no; el proyecto usa el nombre genérico `rehab`. |
| 22 | 2026-12-20 | Tutor | ¿Permiten las normas de la universidad vender a una empresa servicios (instalación, adaptación, alojamiento, mantenimiento) sobre el software del TFG publicado como código libre? | Ver la sección "Marca blanca y despliegue" de `requisitos.md`. |

## Resueltas

| Nº | Fecha | Duda | Respuesta |
|---|---|---|---|
| 1 | 2026-12-17 | ¿Cómo se definen las plazas por semana si cambian con meses de antelación? | Plazas por plan con vigencia por fechas, más ajuste de una semana concreta. Ver `requisitos.md`. |
| 4 | 2026-12-17 | Acceso de pacientes y coste de los SMS. | Contraseña + passkey al activar la cuenta; recuperación por SMS; los SMS los paga la empresa. |
| 10 | 2026-12-17 | ¿Importar los Excel actuales? | Fuera de la V1; solo si sobra tiempo. |
| 13 | 2026-12-17 | Zona horaria. | Se guarda en UTC. Horas del centro (llegadas, sesiones) en hora canaria; marcas de tiempo de mensajes en la hora local del dispositivo del paciente. |
| 11 | 2026-12-19 | Confirmación final del stack. | Confirmado: Rust + Axum + SQLx + PostgreSQL, Angular PWA, Docker Compose. |
