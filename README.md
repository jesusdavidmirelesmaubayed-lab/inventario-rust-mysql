# Inventario de productos — Rust + MySQL + DAO

Aplicación de consola que permite administrar categorías y productos mediante operaciones CRUD (crear, consultar, actualizar y eliminar). Está desarrollada en Rust y utiliza MySQL como sistema gestor de base de datos.

## Características

- CRUD de categorías.
- CRUD de productos.
- Cada producto pertenece a una categoría.
- Listado de productos mostrando el nombre de su categoría.
- Separación de responsabilidades mediante el patrón DAO.
- Consultas SQL parametrizadas para evitar concatenar datos del usuario en las sentencias.
- Configuración de conexión mediante variables de entorno.

## Tecnologías

- Rust (edition 2021)
- MySQL 8+
- Tokio
- SQLx
- dotenvy

## Requisitos

1. Tener instalado Rust y Cargo: https://www.rust-lang.org/tools/install
2. Tener MySQL Server instalado y en ejecución.
3. Crear la base de datos y las tablas usando `database/schema.sql`.

## Configuración

Clona el repositorio:

```bash
git clone https://github.com/USUARIO/inventario-rust-mysql.git
cd inventario-rust-mysql
```

Crea la base de datos y las tablas. Puedes ejecutar el script desde MySQL Workbench o desde la terminal:

```bash
mysql -u root -p < database/schema.sql
```

Copia `.env.example` y crea tu archivo `.env`:

**Windows PowerShell**
```powershell
Copy-Item .env.example .env
```

**Linux / macOS**
```bash
cp .env.example .env
```

Edita `.env` y coloca el usuario, contraseña, host y nombre de la base de datos correctos:

```env
DATABASE_URL=mysql://root:tu_clave@localhost:3306/inventario_db
```

Si la contraseña contiene caracteres especiales (por ejemplo `@`, `#`, `/` o `:`), debes codificarlos para URL en `DATABASE_URL`.

## Ejecutar

```bash
cargo run
```

La primera ejecución descargará las dependencias y compilará el proyecto. El programa mostrará un menú interactivo.

## Estructura del proyecto

```text
inventario_rust_mysql/
├── database/
│   └── schema.sql
├── src/
│   ├── dao/
│   │   ├── category_dao.rs
│   │   ├── mod.rs
│   │   └── product_dao.rs
│   ├── db.rs
│   ├── main.rs
│   ├── models.rs
│   └── ui.rs
├── .env.example
├── .gitignore
├── Cargo.toml
└── README.md
```

## Patrón DAO

El patrón **Data Access Object (DAO)** separa el acceso a los datos del resto de la aplicación:

- `models.rs`: define las estructuras `Category` y `Product`.
- `dao/category_dao.rs`: contiene las operaciones SQL de categorías.
- `dao/product_dao.rs`: contiene las operaciones SQL de productos.
- `db.rs`: crea el pool de conexiones MySQL.
- `ui.rs`: presenta el menú y recibe los datos del usuario.
- `main.rs`: inicia la aplicación y coordina sus componentes.

La interfaz no ejecuta sentencias SQL directamente: solicita las operaciones a los objetos DAO. Esto facilita mantener, probar o cambiar la capa de persistencia.

## Operaciones disponibles

### Categorías
- Registrar categoría.
- Listar categorías.
- Modificar categoría.
- Eliminar categoría (MySQL impedirá eliminarla si todavía tiene productos asociados).

### Productos
- Registrar producto.
- Listar productos.
- Buscar producto por ID.
- Modificar producto.
- Eliminar producto.

## Publicarlo en GitHub

Antes de publicar, revisa el campo `repository` de `Cargo.toml` y sustituye `USUARIO` por tu nombre de usuario de GitHub. No subas el archivo `.env`: está excluido mediante `.gitignore`.

```bash
git init
git add .
git commit -m "Proyecto CRUD de inventario en Rust con MySQL y DAO"
git branch -M main
git remote add origin https://github.com/TU-USUARIO/inventario-rust-mysql.git
git push -u origin main
```

## Notas

- El proyecto usa consultas dinámicas de SQLx (`query` y `query_as`), por lo que no necesita conectarse a MySQL durante la compilación.
- Los precios se almacenan como `DECIMAL(10,2)`.
- La cantidad disponible se almacena como entero no negativo.
- La eliminación de una categoría está restringida cuando existen productos relacionados, para evitar perder la integridad referencial.
