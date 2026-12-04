use anyhow::{anyhow, Result};
use std::io::{self, Write};

use crate::{
    dao::{category_dao::CategoryDao, product_dao::ProductDao},
    models::Category,
};

fn read_line(prompt: &str) -> Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut value = String::new();
    io::stdin().read_line(&mut value)?;
    Ok(value.trim().to_string())
}

fn read_required(prompt: &str) -> Result<String> {
    loop {
        let value = read_line(prompt)?;
        if !value.is_empty() {
            return Ok(value);
        }
        println!("Este campo no puede estar vacío.");
    }
}

fn read_u64(prompt: &str) -> Result<u64> {
    loop {
        let value = read_required(prompt)?;
        match value.parse::<u64>() {
            Ok(number) => return Ok(number),
            Err(_) => println!("Introduce un número entero válido."),
        }
    }
}

fn read_u32(prompt: &str) -> Result<u32> {
    loop {
        let value = read_required(prompt)?;
        match value.parse::<u32>() {
            Ok(number) => return Ok(number),
            Err(_) => println!("Introduce un entero no negativo válido."),
        }
    }
}

fn read_price(prompt: &str) -> Result<rust_decimal::Decimal> {
    loop {
        let value = read_required(prompt)?;

        match value.replace(',', ".").parse::<rust_decimal::Decimal>() {
            Ok(number) if number >= rust_decimal::Decimal::ZERO => {
                return Ok(number);
            }
            _ => println!("Introduce un precio válido mayor o igual a cero."),
        }
    }
}

fn read_optional(prompt: &str) -> Result<Option<String>> {
    let value = read_line(prompt)?;
    if value.is_empty() { Ok(None) } else { Ok(Some(value)) }
}

fn choose_category(categories: &[Category]) -> Result<u64> {
    if categories.is_empty() {
        return Err(anyhow!("No hay categorías registradas. Crea una categoría primero."));
    }
    println!("\nCategorías disponibles:");
    for category in categories {
        println!("  {}. {}", category.id, category.name);
    }
    loop {
        let id = read_u64("ID de la categoría: ")?;
        if categories.iter().any(|category| category.id == id) {
            return Ok(id);
        }
        println!("Ese ID no corresponde a una categoría de la lista.");
    }
}

pub async fn run(category_dao: &CategoryDao, product_dao: &ProductDao) -> Result<()> {
    loop {
        println!("\n========== INVENTARIO ==========");
        println!("1. Registrar categoría");
        println!("2. Listar categorías");
        println!("3. Actualizar categoría");
        println!("4. Eliminar categoría");
        println!("5. Registrar producto");
        println!("6. Listar productos");
        println!("7. Buscar producto por ID");
        println!("8. Actualizar producto");
        println!("9. Eliminar producto");
        println!("0. Salir");

        match read_line("Selecciona una opción: ")?.as_str() {
            "1" => {
                let name = read_required("Nombre: ")?;
                let description = read_optional("Descripción (opcional): ")?;
                let id = category_dao.create(&name, description.as_deref()).await?;
                println!("Categoría registrada con ID {id}.");
            }
            "2" => {
                let categories = category_dao.find_all().await?;
                if categories.is_empty() { println!("No hay categorías registradas."); }
                for c in categories {
                    println!("#{} | {} | {}", c.id, c.name, c.description.as_deref().unwrap_or("-"));
                }
            }
            "3" => {
                let id = read_u64("ID de la categoría: ")?;
                let name = read_required("Nuevo nombre: ")?;
                let description = read_optional("Nueva descripción (vacío = sin descripción): ")?;
                let affected = category_dao.update(id, &name, description.as_deref()).await?;
                println!("{}", if affected > 0 { "Categoría actualizada." } else { "No se encontró esa categoría." });
            }
            "4" => {
                let id = read_u64("ID de la categoría a eliminar: ")?;
                match category_dao.delete(id).await {
                    Ok(affected) if affected > 0 => println!("Categoría eliminada."),
                    Ok(_) => println!("No se encontró esa categoría."),
                    Err(_) => println!("No se pudo eliminar. Comprueba que no tenga productos asociados."),
                }
            }
            "5" => {
                let name = read_required("Nombre del producto: ")?;
                let description = read_optional("Descripción (opcional): ")?;
                let price = read_price("Precio: ")?;
                let stock = read_u32("Cantidad en inventario: ")?;
                let categories = category_dao.find_all().await?;
                let category_id = choose_category(&categories)?;
                let id = product_dao.create(&name, description.as_deref(), price, stock, category_id).await?;
                println!("Producto registrado con ID {id}.");
            }
            "6" => {
                let products = product_dao.find_all().await?;
                if products.is_empty() { println!("No hay productos registrados."); }
                for p in products {
                    println!("#{} | {} | ${:.2} | Stock: {} | Categoría: {}",
                        p.id, p.name, p.price, p.stock, p.category_name);
                }
            }
            "7" => {
                let id = read_u64("ID del producto: ")?;
                match product_dao.find_by_id(id).await? {
                    Some(p) => println!("#{} | {} | {} | ${:.2} | Stock: {} | Categoría ID: {}",
                        p.id, p.name, p.description.as_deref().unwrap_or("-"), p.price, p.stock, p.category_id),
                    None => println!("No se encontró ese producto."),
                }
            }
            "8" => {
                let id = read_u64("ID del producto a actualizar: ")?;
                if product_dao.find_by_id(id).await?.is_none() {
                    println!("No se encontró ese producto.");
                    continue;
                }
                let name = read_required("Nuevo nombre: ")?;
                let description = read_optional("Nueva descripción (opcional): ")?;
                let price = read_price("Nuevo precio: ")?;
                let stock = read_u32("Nueva cantidad: ")?;
                let categories = category_dao.find_all().await?;
                let category_id = choose_category(&categories)?;
                product_dao.update(id, &name, description.as_deref(), price, stock, category_id).await?;
                println!("Producto actualizado.");
            }
            "9" => {
                let id = read_u64("ID del producto a eliminar: ")?;
                let affected = product_dao.delete(id).await?;
                println!("{}", if affected > 0 { "Producto eliminado." } else { "No se encontró ese producto." });
            }
            "0" => {
                println!("Hasta luego.");
                break;
            }
            _ => println!("Opción no válida."),
        }
    }
    Ok(())
}
