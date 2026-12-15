import { Link } from "react-router";
import { BrowseContext, entryPath, type DirEntryData } from "./BrowseContext"
import { useContext, useEffect, useRef } from "react";
import { Thumbnail } from "../../components/Thumbnail";
import { Icon } from "@fluentui/react";
import { FileIconType, getFileTypeIconProps } from "@fluentui/react-file-type-icons";
import { useAuth } from "react-oidc-context";
import meatball from "../../assets/meatball.svg"

export type DirEntryProps = {
    entry: DirEntryData,
}


export const DirEntry = (props: DirEntryProps) => {
    const { entry } = props;

    const auth = useAuth();

    const browseContext = useContext(BrowseContext)!;

    const isHighlighted = browseContext.currentHighLight() === entry.reference_id;

    const selfRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (isHighlighted) {
            setTimeout(() => {
                selfRef.current?.scrollIntoView({ behavior: "smooth", block: "center" });
            }, 100)
        }
    }, [isHighlighted])

    const meatballHover = browseContext.getMeatball() === entry.reference_id;

    const content = <div ref={selfRef}
        className={`
            rounded-md w-full h-full bg-amber-50 
            flex flex-row justify-between 
            ${!meatballHover ? "hover:bg-amber-100" : ""} 
            ${isHighlighted ? "outline-amber-500 outline-4 outline-solid scrollToMe" : ""} 
            ${(entry.is_pending || browseContext.isPagePending()) ? "opacity-80 pointer-events-none" : ""}
        `} >
        <div className="flex flex-row items-center m-2 max-w-36 max-h-20">
            {entry.has_thumbnail && <Thumbnail entry={entry} size="large" />}
            {!entry.has_thumbnail && !entry.is_dir && entry.mime && <Icon  {...getFileTypeIconProps({ extension: entry.mime?.split("/")[1], size: 96 })} />}
            {!entry.has_thumbnail && !entry.is_dir && !entry.mime && <Icon {...getFileTypeIconProps({ type: FileIconType.genericFile, size: 96 })} />}
            {entry.is_dir && entry.is_private_root && <img src="/locked-folder.svg" className="h-24"></img>}
            {entry.is_dir && !entry.is_private_root && <Icon {...getFileTypeIconProps({ type: FileIconType.folder, size: 96 })} />}
        </div>
        <div className="flex h-full min-w-0 flex-col items-end relative">
            {<div className={`shrink-0 overflow-hidden hover:bg-amber-200 rounded-2xl px-1 mt-1 ${(!auth.isAuthenticated || entry.is_private_root) ? "invisible" : ""}`}
                onClick={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    browseContext.setMeatball(entry.reference_id);
                }}
            >
                <img src={meatball} width={30} style={{ marginTop: -4, marginBottom: -4 }} />
            </div>}

            {meatballHover && <div className="w-36 absolute -right-36 top-0 z-30 rounded-2xl">
                <button className="h-12 w-full bg-gray-300 hover:bg-gray-400" onClick={(e) => {
                    e.stopPropagation();
                    e.preventDefault();
                    // deleteItem(entry.relative_name);
                }}>Delete</button>
                <button className="h-12 w-full bg-gray-300 hover:bg-gray-400" onClick={(e) => {
                    e.stopPropagation();
                    e.preventDefault();
                    const newName = prompt("Enter new name:", entry.relative_name);
                    if (newName) {
                        // renameItem(entry.relative_name, newName);
                    }
                }}>Rename</button>
                <button className="h-12 w-full bg-gray-300 hover:bg-gray-400" onClick={(e) => {
                    e.stopPropagation();
                    e.preventDefault();
                    // stopActiveMeatball();
                    // moveItem(entry.relative_name);
                }}>Move</button>


                {entry.access_key && <button className="h-12 w-full bg-gray-300 hover:bg-gray-400" onClick={(e) => {
                    e.stopPropagation();
                    e.preventDefault();
                    const durationStr = prompt("Link valid duration (seconds):");
                    const duration = Number(durationStr);
                    if (Number.isNaN(duration)) {
                        alert("Invalid duration")
                        return;
                    }
                    // createPublicLink(duration);
                }}>Create public link</button>}
            </div>}
            <p className="-mt-1 mx-3 mb-3 text-right whitespace-normal wrap-anywhere line-clamp-2">
                {entry.relative_name}
            </p>
        </div>
    </div>

    if (entry.is_dir) {
        return <Link className="m-4 w-10/12 md:w-72 h-24" to={`/browse/${entryPath(entry)}`}>{content}</Link>
    } else {
        return <a className="m-4 w-10/12 md:w-72 h-24" href={`/file/${entryPath(entry)}`}>{content}</a>;
    }
}