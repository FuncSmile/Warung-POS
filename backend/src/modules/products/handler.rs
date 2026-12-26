use axum::{
    extract::{Multipart, Path, Query, State},
    response::IntoResponse,
    Json,
};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;
use validator::Validate;

use crate::{
    infrastructure::{
        error::{AppError, AppResult},
        response::ApiResponse,
    },
    middleware::auth::AuthUser,
    modules::products::{
        dto::{
            CreateCategoryRequest, CreateProductRequest, ListProductsQuery, UpdateCategoryRequest,
            UpdateProductRequest, UploadResponseDto,
        },
        service,
    },
    state::AppState,
};

#[utoipa::path(
    get,
    path = "/api/v1/categories",
    tag = "Products",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Daftar kategori", body = ApiResponse<Vec<CategoryDto>>))
)]
pub async fn list_categories(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let data = service::list_categories(&state.pool, user.user_id).await?;
    Ok(ApiResponse::ok("Daftar kategori berhasil diambil", data))
}

#[utoipa::path(
    post,
    path = "/api/v1/categories",
    tag = "Products",
    security(("bearer_auth" = [])),
    request_body = CreateCategoryRequest,
    responses((status = 201, description = "Kategori dibuat", body = ApiResponse<CategoryDto>))
)]
pub async fn create_category(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateCategoryRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::create_category(&state.pool, user.user_id, req).await?;
    Ok(ApiResponse::created("Kategori berhasil dibuat", data))
}

#[utoipa::path(
    patch,
    path = "/api/v1/categories/{id}",
    tag = "Products",
    security(("bearer_auth" = [])),
    request_body = UpdateCategoryRequest,
    responses((status = 200, description = "Kategori diperbarui", body = ApiResponse<CategoryDto>))
)]
pub async fn update_category(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateCategoryRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::update_category(&state.pool, user.user_id, id, req).await?;
    Ok(ApiResponse::ok("Kategori berhasil diperbarui", data))
}

#[utoipa::path(
    get,
    path = "/api/v1/products",
    tag = "Products",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Daftar produk", body = ApiResponse<Vec<ProductDto>>))
)]
pub async fn list_products(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListProductsQuery>,
) -> AppResult<impl IntoResponse> {
    let (data, meta) = service::list_products(&state.pool, user.user_id, query).await?;
    Ok(ApiResponse::paginated(
        "Daftar produk berhasil diambil",
        data,
        meta,
    ))
}

#[utoipa::path(
    get,
    path = "/api/v1/products/{id}",
    tag = "Products",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Detail produk", body = ApiResponse<ProductDto>))
)]
pub async fn get_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::get_product(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Detail produk berhasil diambil", data))
}

#[utoipa::path(
    post,
    path = "/api/v1/products",
    tag = "Products",
    security(("bearer_auth" = [])),
    request_body = CreateProductRequest,
    responses((status = 201, description = "Produk dibuat", body = ApiResponse<ProductDto>))
)]
pub async fn create_product(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateProductRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::create_product(&state.pool, user.user_id, req).await?;
    Ok(ApiResponse::created("Produk berhasil dibuat", data))
}

#[utoipa::path(
    patch,
    path = "/api/v1/products/{id}",
    tag = "Products",
    security(("bearer_auth" = [])),
    request_body = UpdateProductRequest,
    responses((status = 200, description = "Produk diperbarui", body = ApiResponse<ProductDto>))
)]
pub async fn update_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateProductRequest>,
) -> AppResult<impl IntoResponse> {
    req.validate()?;
    let data = service::update_product(&state.pool, user.user_id, id, req).await?;
    Ok(ApiResponse::ok("Produk berhasil diperbarui", data))
}

#[utoipa::path(
    delete,
    path = "/api/v1/products/{id}",
    tag = "Products",
    security(("bearer_auth" = [])),
    responses((status = 200, description = "Produk diarsipkan", body = ApiResponse<ProductDto>))
)]
pub async fn archive_product(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let data = service::archive_product(&state.pool, user.user_id, id).await?;
    Ok(ApiResponse::ok("Produk berhasil diarsipkan", data))
}

pub async fn upload_product_image(
    State(state): State<AppState>,
    _user: AuthUser,
    mut multipart: Multipart,
) -> AppResult<impl IntoResponse> {
    let upload_root = std::path::Path::new(&state.config.upload_dir).join("products");
    tokio::fs::create_dir_all(&upload_root)
        .await
        .map_err(|_| AppError::internal_msg("Gagal menyiapkan direktori upload"))?;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::bad_request("Payload upload tidak valid"))?
    {
        if field.name() != Some("file") && field.name() != Some("image") {
            continue;
        }
        let content_type = field.content_type().unwrap_or("").to_lowercase();
        let ext = match content_type.as_str() {
            "image/jpeg" | "image/jpg" => "jpg",
            "image/png" => "png",
            "image/webp" => "webp",
            _ => {
                let fname = field.file_name().unwrap_or("").to_lowercase();
                if fname.ends_with(".jpg") || fname.ends_with(".jpeg") {
                    "jpg"
                } else if fname.ends_with(".png") {
                    "png"
                } else if fname.ends_with(".webp") {
                    "webp"
                } else {
                    return Err(AppError::unprocessable(
                        "INVALID_FILE_TYPE",
                        "Hanya file gambar JPG, PNG, atau WEBP yang diperbolehkan",
                    ));
                }
            }
        };

        let bytes = field
            .bytes()
            .await
            .map_err(|_| AppError::bad_request("Gagal membaca file upload"))?;

        if bytes.is_empty() {
            return Err(AppError::bad_request("File gambar kosong"));
        }
        if bytes.len() > state.config.max_upload_bytes {
            return Err(AppError::unprocessable(
                "FILE_TOO_LARGE",
                "Ukuran gambar melebihi batas maksimal 5MB",
            ));
        }

        let filename = format!("{}.{}", Uuid::new_v4(), ext);
        let full_path = upload_root.join(&filename);
        let mut f = tokio::fs::File::create(&full_path)
            .await
            .map_err(|_| AppError::internal_msg("Gagal menyimpan file gambar"))?;
        f.write_all(&bytes)
            .await
            .map_err(|_| AppError::internal_msg("Gagal menulis file gambar"))?;

        let image_url = format!("/uploads/products/{}", filename);
        return Ok(ApiResponse::created(
            "Gambar produk berhasil diunggah",
            UploadResponseDto { image_url },
        ));
    }

    Err(AppError::bad_request("Field file gambar tidak ditemukan"))
}
