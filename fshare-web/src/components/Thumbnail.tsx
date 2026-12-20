import { entryPath, type DirEntryData } from "../pages/browse/BrowseContext";

export type ThumbnailProps = {
    entry: DirEntryData
    size: "small" | "large"
}

export const Thumbnail = (props: ThumbnailProps) => {
    const { entry, size } = props;

    return <img
        src={`/thumbnail/${entryPath(entry)}`}
        className={size === "small" ? "max-w-14 rounded-md" : "max-w-32 rounded-md"}
    />

}