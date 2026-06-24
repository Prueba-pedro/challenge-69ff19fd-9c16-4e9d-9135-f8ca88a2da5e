# Desarrollo de una API REST en Rust con Actix Web y Diesel ORM

Necesitas construir una API REST para un servicio de gestión de usuarios en una aplicación fintech. La API debe permitir la creación, lectura, actualización y eliminación de usuarios. Los usuarios tienen atributos como nombre, email y rol. La API debe validar la unicidad del email y manejar errores de forma adecuada. El sistema debe ser capaz de procesar al menos 1 000 solicitudes por segundo en hora pico y mantener una latencia inferior a 50ms para el 95% de las solicitudes.

## Informacion General

| Campo | Valor |
|-------|-------|
| **Tema** | rust-actix-web |
| **Nivel** | junior-l1 |
| **Tipo** | practical |
| **Tiempo estimado** | 8 horas |

## Fases del Reto

### Fase 0: Configuración del Proyecto

**Objetivo:** Obtener el proyecto base funcional enviando el Código Base a un asistente de IA, que lo analizará, corregirá errores y generará un ZIP listo para usar.

**Tiempo estimado:** 15-30 minutos

**Instrucciones:**

- Asegúrate de tener instalado para ejecutar el proyecto: Un IDE o editor de código.
- Copia todo el contenido del campo **Código Base** de este reto — incluyendo el texto de instrucciones que aparece al inicio.
- Abre un asistente de IA (Claude en claude.ai, ChatGPT o Gemini — se recomienda Claude), pega el contenido copiado en el chat y envíalo.
- El asistente analizará los archivos, corregirá errores y generará un archivo ZIP descargable. Descárgalo y extráelo en la carpeta donde quieras trabajar.
- Verifica que el proyecto arranca sin errores.

**Entregable:** El proyecto compila/arranca sin errores.

<details>
<summary>Pistas de conocimiento</summary>

- Copia el Código Base completo incluyendo el texto de instrucciones al inicio — esas instrucciones le indican al asistente exactamente qué hacer con los archivos.
- Si el asistente no genera el ZIP automáticamente al terminar el análisis, escríbele: "genera el ZIP ahora".
- Si el proyecto tiene errores al arrancar, comparte el mensaje de error con el mismo asistente para que lo corrija.

</details>

### Fase 1: Definición del modelo de datos y validación de email

**Objetivo:** Definir el modelo de datos para los usuarios y asegurar que el email sea único.

**Tiempo estimado:** 2 horas

**Instrucciones:**

- Diseña el modelo de datos para los usuarios, incluyendo los atributos necesarios.
- Implementa la validación para asegurar que el email sea único en la base de datos.

**Entregable:** Modelo de datos para usuarios y validación de email única.

<details>
<summary>Pistas de conocimiento</summary>

- Considera cómo representar la unicidad del email en el modelo de datos.
- Piensa en cómo manejar los errores de validación en la API.

</details>

### Fase 2: Implementación de endpoints CRUD

**Objetivo:** Implementar los endpoints para crear, leer, actualizar y eliminar usuarios.

**Tiempo estimado:** 3 horas

**Instrucciones:**

- Crea los endpoints para las operaciones CRUD en la API.
- Asegura que los endpoints manejen correctamente los errores y devuelvan los códigos de estado HTTP apropiados.

**Entregable:** Endpoints CRUD para usuarios con manejo de errores.

<details>
<summary>Pistas de conocimiento</summary>

- Considera cómo estructurar los endpoints para seguir las mejores prácticas de REST.
- Piensa en cómo manejar los errores y devolver los códigos de estado HTTP apropiados.

</details>

### Fase 3: Optimización y pruebas de carga

**Objetivo:** Optimizar la API para manejar al menos 1 000 solicitudes por segundo y mantener una latencia inferior a 50ms para el 95% de las solicitudes.

**Tiempo estimado:** 3 horas

**Instrucciones:**

- Optimiza la API para mejorar el rendimiento y la escalabilidad.
- Realiza pruebas de carga para asegurar que la API cumpla con los requisitos de rendimiento.

**Entregable:** API optimizada con pruebas de carga que demuestran el cumplimiento de los requisitos de rendimiento.

<details>
<summary>Pistas de conocimiento</summary>

- Considera técnicas de optimización como el uso de caché, la paralelización de tareas y la reducción de la latencia de la base de datos.
- Piensa en cómo realizar pruebas de carga y medir el rendimiento de la API.

</details>

## Dimensiones Evaluadas

- **queEs**: ¿Qué es un modelo de datos y por qué es importante en una API REST?
- **paraQueSirve**: ¿Para qué sirve la validación de unicidad del email en una API de gestión de usuarios?
- **comoSeUsa**: ¿Cómo se usan los endpoints CRUD en una API REST?
- **erroresComunes**: ¿Cuáles son los errores comunes al implementar una API REST y cómo se pueden evitar?
- **queDecisionesImplica**: ¿Qué decisiones implica la optimización de una API para mejorar el rendimiento y la escalabilidad?

## Criterios de Evaluacion

- Definición del modelo de datos para usuarios con validación de email única.
- Implementación de endpoints CRUD para usuarios con manejo de errores.
- Optimización de la API para manejar al menos 1 000 solicitudes por segundo y mantener una latencia inferior a 50ms para el 95% de las solicitudes.

---

*Reto generado automaticamente por Challenge Generator - Pragma*
