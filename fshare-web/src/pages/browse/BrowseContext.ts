import { createContext } from "react"
import type { ApiError } from "../../api";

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

export const entryPath = (entry: DirEntryData): string => {
    const dirPart = entry.parent_dir ? `${entry.parent_dir}/` : "";
    let pathname = dirPart + entry.relative_name;

    if (entry.is_dir) {
        pathname += "/";
    }

    if (entry.access_key) {
        pathname += `?access_key=${entry.access_key}`;
    }

    return pathname;

}

export type DirContent = {
    entries: DirEntryData[]
}

export type PromptType = null | "rename" | "mkdir" | "delete" | "move";

export type FileuploadStatus = {
    name: string,
    status: "uploading" | "finished" | "failed",
    progess: number,
    error?: string,
}

export type BrowseContextAccess = {
    currentPage: () => string;
    isPagePending: () => boolean;
    refreshPage: () => Promise<void>;
    currentDir: () => DirEntryData[];
    currentHighLight: () => string | null;
    openPrompt: (prompt: PromptType, entryReference?: string) => void;
    currentPrompt: () => { prompt: PromptType, entry: DirEntryData | null } | null;
    closePrompt: () => void;
    renameEntry: (entry: DirEntryData, newName: string) => Promise<ApiError | null>,
    mkdir: (relativeName: string) => Promise<ApiError | null>,
    delete: (entry: DirEntryData) => Promise<ApiError | null>,
    moveEntry: (entry: DirEntryData, chosenDir: string) => Promise<ApiError | null>
    uploadFiles: (files: File[]) => void,
    currentUploads: () => FileuploadStatus[],
}

export const BrowseContext = createContext<BrowseContextAccess | null>(null);