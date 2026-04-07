use intuitionlab_api::{CollectionPageDto, CollectionQueryDto, CollectionResponseDto};

pub fn collection_query_from_parts(
    page: Option<u32>,
    per_page: Option<u32>,
    sort_by: Option<String>,
    sort_dir: Option<String>,
) -> CollectionQueryDto {
    CollectionQueryDto {
        page: page.unwrap_or(1),
        per_page: per_page.unwrap_or(20),
        sort_by,
        sort_dir,
    }
}

pub fn build_collection_response<T, Q, S>(
    items: Vec<T>,
    query: Q,
    collection: &CollectionQueryDto,
    summary: Option<S>,
) -> CollectionResponseDto<T, Q, S> {
    let total_items = items.len();
    let per_page = collection.per_page as usize;
    let page = collection.page as usize;
    let total_pages = if total_items == 0 {
        0
    } else {
        total_items.div_ceil(per_page) as u32
    };
    let start = page.saturating_sub(1).saturating_mul(per_page);
    let paged_items = if start >= total_items {
        Vec::new()
    } else {
        items.into_iter().skip(start).take(per_page).collect()
    };

    CollectionResponseDto {
        items: paged_items,
        page: CollectionPageDto {
            page: collection.page,
            per_page: collection.per_page,
            total_items,
            total_pages,
        },
        query,
        summary,
    }
}

pub fn is_descending(query: &CollectionQueryDto) -> bool {
    query.sort_dir.as_deref() == Some("desc")
}
