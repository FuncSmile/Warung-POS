use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateCategoryRequest {
    #[validate(length(
        min = 1,
        max = 100,
        message = "Nama kategori wajib diisi (maks 100 karakter)"
    ))]
    pub name: String,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateCategoryRequest {
    #[validate(length(
        min = 1,
        max = 100,
        message = "Nama kategori wajib diisi (maks 100 karakter)"
    ))]
    pub name: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CategoryDto {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct CreateProductRequest {
    #[validate(length(min = 1, max = 150, message = "Nama produk wajib diisi"))]
    pub name: String,
    pub category_id: Option<Uuid>,
    #[validate(range(
        min = 0,
        max = 10000000000000i64,
        message = "Harga jual harus antara Rp0 sampai Rp10.000.000.000.000"
    ))]
    pub selling_price: i64,
    #[validate(range(
        min = 0,
        max = 10000000000000i64,
        message = "Harga modal harus antara Rp0 sampai Rp10.000.000.000.000"
    ))]
    pub cost_price: Option<i64>,
    #[validate(range(min = 0, message = "Stok tidak boleh negatif"))]
    pub stock: Option<i32>,
    pub image_url: Option<String>,
}

#[derive(Debug, Deserialize, Validate, ToSchema)]
pub struct UpdateProductRequest {
    #[validate(length(min = 1, max = 150, message = "Nama produk tidak boleh kosong"))]
    pub name: Option<String>,
    pub category_id: Option<Option<Uuid>>,
    #[validate(range(
        min = 0,
        max = 10000000000000i64,
        message = "Harga jual harus antara Rp0 sampai Rp10.000.000.000.000"
    ))]
    pub selling_price: Option<i64>,
    #[validate(range(
        min = 0,
        max = 10000000000000i64,
        message = "Harga modal harus antara Rp0 sampai Rp10.000.000.000.000"
    ))]
    pub cost_price: Option<Option<i64>>,
    #[validate(range(min = 0, message = "Stok tidak boleh negatif"))]
    pub stock: Option<Option<i32>>,
    pub image_url: Option<Option<String>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ListProductsQuery {
    pub search: Option<String>,
    pub category_id: Option<Uuid>,
    pub is_active: Option<bool>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ProductDto {
    pub id: Uuid,
    pub category_id: Option<Uuid>,
    pub category_name: Option<String>,
    pub name: String,
    pub selling_price: i64,
    pub cost_price: Option<i64>,
    pub stock: Option<i32>,
    pub image_url: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct UploadResponseDto {
    pub image_url: String,
}
