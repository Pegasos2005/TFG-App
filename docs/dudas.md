# Dudas abiertas

Registro único de dudas: las que ya había con la empresa y las que vayan surgiendo durante el desarrollo.

**Cómo usarlo:**
- Si al desarrollar surge algo que solo puede decidir la empresa, o el autor, añádelo al final de "Abiertas" con el siguiente número, la fecha y a quién hay que preguntar. No inventes la respuesta: deja el código preparado para cambiarlo fácilmente y marca el punto con un `// TODO(duda-N)`.
- Mientras una duda siga abierta, no construyas nada que dependa de ella sin avisar al autor.
- Cuando llegue la respuesta, mueve la duda a "Resueltas" con la respuesta y la fecha, y actualiza el resto de `docs/` en el mismo cambio. Busca y resuelve sus `TODO(duda-N)`.

## Abiertas

| Nº | Fecha | Para | Duda | Notas |
|---|---|---|---|---|
| 2 | 2026-12-16 | Empresa | Nombres reales de los planes. | En maquetas y seeds se usan nombres inventados. |
| 3 | 2026-12-16 | Empresa | ¿Más idiomas aparte de sueco y español? | |
| 5 | 2026-12-16 | Empresa | ¿Cuánto tiempo tras la estancia se borran PDFs, fotos y mensajes? | |
| 6 | 2026-12-16 | Empresa (protección de datos) | Plazo de conservación de los datos médicos. | Mín. 10 años; el RGPD no permite "para siempre" sin justificación. |
| 7 | 2026-12-16 | Empresa | Qué campos exactos del paciente puede ver el fisio. | Provisional en `modelo-paciente.md`. |
| 8 | 2026-12-16 | Empresa | Qué cambios quieren respecto a su web como referencia de diseño. | |
| 9 | 2026-12-16 | Empresa | ¿Tienen proveedor de hosting? Si no, ¿aceptan pagar un VPS en la UE? | Opciones: OVH, Hetzner, Lightsail Frankfurt. |
| 11 | 2026-12-16 | Autor | Confirmación final del stack (Rust Axum + SQLx + PostgreSQL, Angular PWA). | Docker Compose y estructura del repo ya aceptados. |
| 12 | 2026-12-16 | Autor / empresa | Proveedores de SMS (46elks propuesto) y de email transaccional. | |

## Resueltas

| Nº | Fecha | Duda | Respuesta |
|---|---|---|---|
| 1 | 2026-12-17 | ¿Cómo se definen las plazas por semana si cambian con meses de antelación? | Plazas por plan con vigencia por fechas, más ajuste de una semana concreta. Ver `requisitos.md`. |
| 4 | 2026-12-17 | Acceso de pacientes y coste de los SMS. | Contraseña + passkey al activar la cuenta; recuperación por SMS; los SMS los paga la empresa. |
| 10 | 2026-12-17 | ¿Importar los Excel actuales? | Fuera de la V1; solo si sobra tiempo. |
| 13 | 2026-12-17 | Zona horaria. | Se guarda en UTC. Horas del centro (llegadas, sesiones) en hora canaria; marcas de tiempo de mensajes en la hora local del dispositivo del paciente. |
