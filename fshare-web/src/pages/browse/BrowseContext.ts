import { createContext } from "react"

export type DirEntryData = {
    relative_name: string,
    parent_dir: string,
    is_dir: boolean,
    mime: string | null,
    access_key: string | null,
    has_thumbnail: boolean,
    is_pending: boolean,
    is_private_root: boolean,
    reference_id: string,
}

export type DirContent = {
    entries: DirEntryData[]
}


export type BrowseContextAccess = {
    currentPage: () => string;
    isPagePending: () => boolean;
    currentDir: () => DirEntryData[];
    currentHighLight: () => string | null;
    getMeatball: () => string | null;
    setMeatball: (mb: string | null) => void;
}

export const BrowseContext = createContext<BrowseContextAccess | null>(null);