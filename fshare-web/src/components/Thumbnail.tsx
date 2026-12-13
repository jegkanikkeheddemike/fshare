import { useEffect, useState } from "react";
import type { DirEntry } from "../shared/dirEntry";
import { api } from "../api";


export type ThumbnailProps = {
    entry: DirEntry
    size: "small" | "large"
}

export const Thumbnail = (props: ThumbnailProps) => {
    const { entry, size } = props;

    const [url, setUrl] = useState<string | null>(null);

    useEffect(() => {
        if (entry.has_thumbnail) {
            const access_key = entry.access_key ? `?access_key=${entry.access_key}` : "";
            api(`/thumbnail/${entry.parent_dir}/${entry.relative_name}${access_key}`).then(async (resp) => {
                if (resp.ok) {
                    const blob = await resp.blob();
                    setUrl(URL.createObjectURL(blob));
                }
            });

        }
    }, [entry.has_thumbnail, entry.parent_dir, entry.access_key, entry.relative_name])

    if (url) {
        return <img 
            src={url} 
            className={size === "small" ? "max-w-14 p-1 rounded-lg" : "max-w-36 rounded-xl p-2"} 
        />
    }
    return <></>
}