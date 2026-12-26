use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    infrastructure::{
        error::{AppError, AppResult},
        response::{normalize_pagination, PaginationMeta},
    },
    modules::products::{
        dto::{
            CategoryDto, CreateCategoryRequest, CreateProductRequest, ListProductsQuery,
            ProductDto, UpdateCategoryRequest, UpdateProductRequest,
        },
        model::{CategoryRow, ProductRow},
    },
};

fn to_product_dto(row: ProductRow) -> ProductDto {
    ProductDto {
        id: row.id,
        category_id: row.category_id,
        category_name: row.category_name,
        name: row.name,
        selling_price: row.selling_price,
        cost_price: row.cost_price,
        stock: row.stock,
        image_url: row.image_url,
        is_active: row.is_active,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

pub async fn list_categories(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<CategoryDto>> {
    let rows = sqlx::query_as::<_, CategoryRow>(
        "SELECT id, user_id, name, created_at FROM categories
         WHERE user_id = $1 ORDER BY name ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| CategoryDto {
            id: r.id,
            name: r.name,
            created_at: r.created_at,
        })
        .collect())
}

pub async fn create_category(
    pool: &PgPool,
    user_id: Uuid,
    req: CreateCategoryRequest,
) -> AppResult<CategoryDto> {
    let name = req.name.trim().to_string();
    let row = sqlx::query_as::<_, CategoryRow>(
        "INSERT INTO categories (id, user_id, name) VALUES ($1, $2, $3)
         RETURNING id, user_id, name, created_at",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(&name)
    .fetch_one(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) if db_err.code().as_deref() == Some("23505") => {
            AppError::conflict("CATEGORY_EXISTS", "Nama kategori sudah ada")
        }
        other => AppError::from(other),
    })?;

    Ok(CategoryDto {
        id: row.id,
        name: row.name,
        created_at: row.created_at,
    })
}

pub async fn update_category(
    pool: &PgPool,
    user_id: Uuid,
    category_id: Uuid,
    req: UpdateCategoryRequest,
) -> AppResult<CategoryDto> {
    let name = req.name.trim().to_string();
    let row = sqlx::query_as::<_, CategoryRow>(
        "UPDATE categories SET name = $1
         WHERE id = $2 AND user_id = $3
         RETURNING id, user_id, name, created_at",
    )
    .bind(&name)
    .bind(category_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) if db_err.code().as_deref() == Some("23505") => {
            AppError::conflict("CATEGORY_EXISTS", "Nama kategori sudah ada")
        }
        other => AppError::from(other),
    })?
    .ok_or_else(|| AppError::not_found("Kategori tidak ditemukan"))?;

    Ok(CategoryDto {
        id: row.id,
        name: row.name,
        created_at: row.created_at,
    })
}

async fn ensure_category_owned(pool: &PgPool, user_id: Uuid, category_id: Uuid) -> AppResult<()> {
    let exists: Option<(Uuid,)> =
        sqlx::query_as("SELECT id FROM categories WHERE id = $1 AND user_id = $2")
            .bind(category_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if exists.is_none() {
        return Err(AppError::unprocessable(
            "INVALID_CATEGORY",
            "Kategori tidak ditemukan",
        ));
    }
    Ok(())
}

pub async fn list_products(
    pool: &PgPool,
    user_id: Uuid,
    query: ListProductsQuery,
) -> AppResult<(Vec<ProductDto>, PaginationMeta)> {
    let (page, per_page, offset) = normalize_pagination(query.page, query.per_page);
    let search = query
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s));

    let total: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM products p
         WHERE p.user_id = $1
           AND ($2::TEXT IS NULL OR p.name ILIKE $2)
           AND ($3::UUID IS NULL OR p.category_id = $3)
           AND ($4::BOOLEAN IS NULL OR p.is_active = $4)",
    )
    .bind(user_id)
    .bind(&search)
    .bind(query.category_id)
    .bind(query.is_active)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, ProductRow>(
        "SELECT p.id, p.user_id, p.category_id, c.name AS category_name,
                p.name, p.selling_price, p.cost_price, p.stock, p.image_url,
                p.is_active, p.created_at, p.updated_at
         FROM products p
         LEFT JOIN categories c ON c.id = p.category_id AND c.user_id = p.user_id
         WHERE p.user_id = $1
           AND ($2::TEXT IS NULL OR p.name ILIKE $2)
           AND ($3::UUID IS NULL OR p.category_id = $3)
           AND ($4::BOOLEAN IS NULL OR p.is_active = $4)
         ORDER BY p.is_active DESC, p.name ASC
         LIMIT $5 OFFSET $6",
    )
    .bind(user_id)
    .bind(&search)
    .bind(query.category_id)
    .bind(query.is_active)
    .bind(per_page)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok((
        rows.into_iter().map(to_product_dto).collect(),
        PaginationMeta::new(page, per_page, total.0),
    ))
}

pub async fn get_product(pool: &PgPool, user_id: Uuid, product_id: Uuid) -> AppResult<ProductDto> {
    let row = sqlx::query_as::<_, ProductRow>(
        "SELECT p.id, p.user_id, p.category_id, c.name AS category_name,
                p.name, p.selling_price, p.cost_price, p.stock, p.image_url,
                p.is_active, p.created_at, p.updated_at
         FROM products p
         LEFT JOIN categories c ON c.id = p.category_id AND c.user_id = p.user_id
         WHERE p.id = $1 AND p.user_id = $2",
    )
    .bind(product_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("Produk tidak ditemukan"))?;

    Ok(to_product_dto(row))
}

pub async fn create_product(
    pool: &PgPool,
    user_id: Uuid,
    req: CreateProductRequest,
) -> AppResult<ProductDto> {
    if let Some(cat_id) = req.category_id {
        ensure_category_owned(pool, user_id, cat_id).await?;
    }
    let id = Uuid::new_v4();
    let name = req.name.trim().to_string();
    let image_url = req
        .image_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    sqlx::query(
        "INSERT INTO products (id, user_id, category_id, name, selling_price, cost_price, stock, image_url, is_active)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, TRUE)",
    )
    .bind(id)
    .bind(user_id)
    .bind(req.category_id)
    .bind(&name)
    .bind(req.selling_price)
    .bind(req.cost_price)
    .bind(req.stock)
    .bind(image_url)
    .execute(pool)
    .await?;

    get_product(pool, user_id, id).await
}

pub async fn update_product(
    pool: &PgPool,
    user_id: Uuid,
    product_id: Uuid,
    req: UpdateProductRequest,
) -> AppResult<ProductDto> {
    let current = get_product(pool, user_id, product_id).await?;

    let category_id = match req.category_id {
        Some(Some(cid)) => {
            ensure_category_owned(pool, user_id, cid).await?;
            Some(cid)
        }
        Some(None) => None,
        None => current.category_id,
    };

    let name = req
        .name
        .map(|s| s.trim().to_string())
        .unwrap_or(current.name);
    let selling_price = req.selling_price.unwrap_or(current.selling_price);
    let cost_price = req.cost_price.unwrap_or(current.cost_price);
    let stock = req.stock.unwrap_or(current.stock);
    let image_url = match req.image_url {
        Some(opt) => opt.and_then(|s| {
            let t = s.trim().to_string();
            if t.is_empty() {
                None
            } else {
                Some(t)
            }
        }),
        None => current.image_url,
    };
    let is_active = req.is_active.unwrap_or(current.is_active);

    sqlx::query(
        "UPDATE products
         SET category_id = $1, name = $2, selling_price = $3, cost_price = $4,
             stock = $5, image_url = $6, is_active = $7, updated_at = NOW()
         WHERE id = $8 AND user_id = $9",
    )
    .bind(category_id)
    .bind(name)
    .bind(selling_price)
    .bind(cost_price)
    .bind(stock)
    .bind(image_url)
    .bind(is_active)
    .bind(product_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    get_product(pool, user_id, product_id).await
}

/// Safe-archives a product instead of permanently deleting it (FR-002).
pub async fn archive_product(
    pool: &PgPool,
    user_id: Uuid,
    product_id: Uuid,
) -> AppResult<ProductDto> {
    let updated = sqlx::query(
        "UPDATE products SET is_active = FALSE, updated_at = NOW()
         WHERE id = $1 AND user_id = $2",
    )
    .bind(product_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    if updated.rows_affected() == 0 {
        return Err(AppError::not_found("Produk tidak ditemukan"));
    }

    get_product(pool, user_id, product_id).await
}
