export type DirEntry = {
    relative_name: string,
    parent_dir: string,
    is_dir: boolean,
    mime: string | null,
    access_key: string | null,
    has_thumbnail: boolean,
    is_pending: boolean,
    is_private_root: boolean,
}