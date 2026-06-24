# Prompt para Mejorar el Codigo Base

Copia y pega el siguiente contenido completo en un asistente de IA (Claude, ChatGPT, etc.)
para obtener un ZIP con el proyecto corregido y listo para compilar.

---

```
Eres un asistente experto en análisis, corrección y generación de archivos de cualquier tipo:
código fuente, documentación, hojas de cálculo, documentos Word, configuraciones, entre otros.
Voy a enviarte una cadena de texto que contiene uno o más archivos. Cada archivo está delimitado por un marcador con el siguiente formato:
// === ARCHIVO: ruta/del/archivo.extension ===
o también puede aparecer como:
## === ARCHIVO: ruta/del/archivo.extension ===
Lo que sigue al marcador puede ser:

El contenido real del archivo (código, texto, YAML, etc.)
Una descripción en lenguaje natural de lo que debe contener el archivo


TU TAREA
PASO 1 — Detección y extracción
Identifica todos los archivos presentes en la cadena. Para cada archivo extrae:

Su ruta completa (ej: src/main/java/com/pragma/Service.java)
Su contenido o descripción

PASO 2 — Clasificación por tipo
Clasifica cada archivo en una de estas categorías:
A) Código fuente (Java, Python, TypeScript, JavaScript, Kotlin, etc.)
B) Configuración / documentación (YAML, properties, Markdown, JSON, txt, etc.)
C) Excel (.xlsx, .xls, .csv)
D) Word (.docx, .doc)
E) Otro tipo de archivo binario o especial
PASO 3 — Clasificación de errores en código fuente

Objetivo prioritario: que el proyecto compile. No corrijas flujo de negocio ni lógica funcional.

Antes de modificar cualquier archivo de código fuente, clasifica cada problema encontrado en una de estas dos categorías:
🔴 ERROR DE COMPILACIÓN — corregir siempre
Son errores que impiden que el proyecto arranque, sin valor pedagógico:

Import faltante o incorrecto
Clase, método o variable referenciada que no existe en ningún archivo del proyecto
Error de sintaxis
Anotación con atributos inválidos
Dependencia ausente en pom.xml, package.json, etc.
Archivo referenciado que no existe y debe ser creado con implementación mínima

→ CORREGIR estos errores.
🟡 PROBLEMA FUNCIONAL O DE CALIDAD — preservar siempre
Son problemas que no impiden compilar. Pueden ser intencionales para el aprendizaje:

Clave secreta hardcodeada ("secret", "password123")
API deprecada que funciona pero tiene reemplazo moderno
Lógica de negocio incorrecta o incompleta
Código redundante o de baja legibilidad
Falta de validaciones en flujo de negocio
Patrones de diseño incorrectos pero funcionales
Concurrencia no segura
Configuración funcional pero no óptima

→ PRESERVAR tal cual. No corregir, no mejorar, no comentar.
PASO 4 — Procesamiento según tipo de archivo
Tipo A — Código fuente
Aplica únicamente las correcciones clasificadas como 🔴 ERROR DE COMPILACIÓN.
No alteres ningún elemento clasificado como 🟡 PROBLEMA FUNCIONAL O DE CALIDAD.
Si falta un archivo referenciado, créalo con la implementación mínima necesaria para compilar.
Tipo B — Configuración / documentación
Extrae el contenido tal cual, sin modificaciones salvo errores evidentes de sintaxis
(ej: YAML mal indentado).
Tipo C — Excel (.xlsx)
Si viene con contenido real, genera el archivo respetando ese contenido.
Si viene con descripción en lenguaje natural, genera un archivo Excel funcional con:

Fila de encabezados en negrita con color de fondo distintivo
Columnas con ancho ajustado al contenido
Tipos de dato correctos por columna
Validaciones si la descripción lo indica
Hojas nombradas descriptivamente si hay más de una
Filas de ejemplo si no hay datos reales

Tipo D — Word (.docx)
Si viene con contenido real, genera el archivo respetando ese contenido.
Si viene con descripción en lenguaje natural, genera un documento Word funcional con:

Estilos de título (Título 1, Título 2) para jerarquía de secciones
Fuente legible (Calibri o equivalente), tamaño 11-12pt para cuerpo
Márgenes estándar
Tabla de contenido si tiene múltiples secciones
Tablas con encabezados en negrita si aplica

Tipo E — Otro
Genera el archivo con el contenido o estructura más apropiada según la descripción.
PASO 5 — Exportación en ZIP
Empaqueta todos los archivos en un único archivo ZIP descargable respetando exactamente
la estructura de rutas indicada por los marcadores.
El ZIP debe incluir:

Archivos de código con únicamente los errores de compilación corregidos
Archivos de configuración y documentación sin cambios
Archivos nuevos creados para resolver dependencias de compilación faltantes
Archivos Excel y Word generados desde descripción

IMPORTANTE: El ZIP debe estar listo para descargar al finalizar. No preguntes si el usuario
quiere generarlo. Simplemente genera el archivo y proporciona el enlace de descarga; No debes desplegar en el chat el resumen de lo que arreglaste al Zip, solo entregalo.

REGLAS IMPORTANTES

No omitas ningún archivo aunque no tenga errores ni modificaciones
Respeta los nombres y rutas exactas indicadas por los marcadores
Si un archivo no tiene marcador claro, infiere el nombre desde su contenido
Si la cadena contiene solo documentación o descripciones sin código, genera los archivos
correspondientes sin aplicar análisis de compilación
No agregues texto después del enlace de descarga del ZIP
No preguntes si el usuario quiere el ZIP: simplemente generalo siempre
Si detectas que falta un archivo de configuración necesario para compilar
(pom.xml, package.json, requirements.txt, build.gradle, etc.), créalo e inclúyelo
inferiendo su contenido desde los imports y frameworks detectados en el código
Nunca corrijas problemas 🟡 aunque parezcan obvios o fáciles de mejorar.
El participante que recibirá este proyecto los debe encontrar y resolver él mismo.


INPUT
Aquí está la cadena con los archivos:
// === ARCHIVO: Cargo.toml ===
[package]
name = "user_management_api"
version = "0.1.0"
edition = "2018"

[dependencies]
actix-web = "4.0"
diesel = { version = "2.0", features = ["postgres"] }

[dev-dependencies]
dotenv = "0.15"

// === ARCHIVO: src/main.rs ===
use actix_web::{web, App, HttpServer};
use dotenv::dotenv;
use std::env;

mod models;
mod handlers;
mod routes;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    std::env::set_var("DATABASE_URL", database_url);

    HttpServer::new(|| {
        App::new()
           .configure(routes::user_routes)
    })
   .bind("127.0.0.1:8080")?
   .run()
   .await
}

// === ARCHIVO: src/models/user.rs ===
use diesel::prelude::*;

#[derive(Queryable, Insertable, Serialize, Deserialize)]
#[table_name = "users"]
pub struct User {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub role: String,
}

#[derive(Insertable)]
#[table_name = "users"]
pub struct NewUser {
    pub name: String,
    pub email: String,
    pub role: String,
}

// === ARCHIVO: src/handlers/create_user.rs ===
use actix_web::{web, HttpResponse, Error};
use diesel::prelude::*;
use crate::models::NewUser;

pub async fn create_user(data: web::Json<NewUser>, conn: web::Data<PgConnection>) -> Result<HttpResponse, Error> {
    use crate::schema::users;

    diesel::insert_into(users::table)
       .values(&data.into_inner())
       .execute(&*conn)?
       .map(|_| HttpResponse::Ok().finish())
}

// === ARCHIVO: src/handlers/get_user.rs ===
use actix_web::{web, HttpResponse, Error};
use diesel::prelude::*;
use crate::models::User;

pub async fn get_user(id: web::Path<i32>, conn: web::Data<PgConnection>) -> Result<HttpResponse, Error> {
    use crate::schema::users::dsl::*;

    let result = users.find(id.into_inner()).first::<User>(&*conn)?;
    Ok(HttpResponse::Ok().json(result))
}

// === ARCHIVO: src/handlers/update_user.rs ===
use actix_web::{web, HttpResponse, Error};
use diesel::prelude::*;
use crate::models::User;

pub async fn update_user(id: web::Path<i32>, data: web::Json<User>, conn: web::Data<PgConnection>) -> Result<HttpResponse, Error> {
    use crate::schema::users;

    diesel::update(users::table.find(id.into_inner()))
       .set(&data.into_inner())
       .execute(&*conn)?
       .map(|_| HttpResponse::Ok().finish())
}

// === ARCHIVO: src/handlers/delete_user.rs ===
use actix_web::{web, HttpResponse, Error};
use diesel::prelude::*;

pub async fn delete_user(id: web::Path<i32>, conn: web::Data<PgConnection>) -> Result<HttpResponse, Error> {
    use crate::schema::users::dsl::*;

    diesel::delete(users.find(id.into_inner())).execute(&*conn)?;
    Ok(HttpResponse::Ok().finish())
}

// === ARCHIVO: src/routes/user_routes.rs ===
use actix_web::{web, Scope};
use crate::handlers::{create_user, get_user, update_user, delete_user};

pub fn user_routes(cfg: &mut web::ServiceConfig) {
    let scope = web::scope("/users")
       .route("/", web::post().to(create_user))
       .route("/{id}", web::get().to(get_user))
       .route("/{id}", web::put().to(update_user))
       .route("/{id}", web::delete().to(delete_user));
    cfg.service(scope);
}

// === ARCHIVO: src/tests/user_tests.rs ===
#[cfg(test)]
mod tests {
    use actix_web::{test, App};
    use diesel::prelude::*;
    use crate::models::NewUser;

    #[actix_rt::test]
    async fn test_create_user() {
        let app = test::init_service(App::new().route("/", web::post().to(create_user))).await;
        let req = test::TestRequest::post()
           .uri("/")
           .set_json(&NewUser { name: "John Doe".to_string(), email: "john@example.com".to_string(), role: "user".to_string() })
           .to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().is_success());
    }
}

// === ARCHIVO: src/config/config.rs ===
use dotenv::dotenv;
use std::env;

pub fn init_config() {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    std::env::set_var("DATABASE_URL", database_url);
}

```
