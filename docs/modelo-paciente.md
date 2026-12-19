# Modelo del paciente

Lista de campos dada por el autor (diciembre de 2026). Los tipos son orientativos **(pendiente de confirmar)**.

| Campo | Tipo orientativo | Notas |
|---|---|---|
| id | UUID | |
| nombre | texto | |
| apellido | texto | |
| dni | texto | Personnummer sueco, formato `AAAAMMDD-XXXX`. Dato muy sensible. |
| telefono | texto | |
| mail | texto | |
| alergias | texto | Dato de salud. |
| fechaEntrada | fecha | |
| fechaSalida | fecha | Puede quedarse varias semanas. |
| plan | referencia al plan | Plan de la estancia. Es una referencia a la tabla de planes, necesaria para garantizar el cupo. |
| hotel | texto | |
| nombreFamiliar | texto | Contacto de emergencia. |
| telefonoFamiliar | texto | |
| company | texto / referencia | Nombre de la empresa con contrato (~7, lista casi fija). |
| correoJefe | texto | |
| telefonoJefe | texto | |
| nombreMedico | texto | |
| numeroMedico | texto | |
| codigoMindmore | texto | Código de otra plataforma, a mano. |
| aprobacionPsicologo | estado + fecha | Estado: Pendiente / Aprobado / Denegado. Lo apunta recepción. |
| aprobacionFisio | estado + fecha | Igual que el anterior. |
| numeroFactura | texto | |
| precio | número o null | |
| notas | texto | |

## Qué ve cada rol

- **Recepción:** todo, y lo edita.
- **Fisio (provisional, pendiente de confirmar):** nombre, apellido, alergias, fechas, plan y notas. No ve factura, precio ni datos del jefe. No edita.
- **Paciente:** su propio perfil **(campos visibles pendientes de confirmar)**.

## Relacionado

- Planes de ejercicios (PDF): varios por paciente, se conservan; se borran tras la estancia según la política de retención.
- Mensajes: de empleado a paciente; se borran tras la estancia.
- Cuenta de usuario del paciente: separada de la ficha; creada por recepción con invitación de un solo uso.
