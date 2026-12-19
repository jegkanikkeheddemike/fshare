import { useEffect, useMemo, useState } from "react";
import { useParams } from "react-router";
import { api_json, api } from "../../api";

import { BrowseContext, entryPath, type BrowseContextAccess, type DirContent, type DirEntryData, type PromptType } from "./BrowseContext";
import { DirList } from "./DirList";
import { useAuth } from "react-oidc-context";


// type UploadInfo = {
//     reference_id: string;
//     upload_url: string;
// }


// type FileuploadStatus = {
//     name: string,
//     status: "uploading" | "finished" | "failed",
//     progess: number,
//     error?: string,
// }

type BrowseContextData = {
    currentPage: string,
    pendingPage: string | null,
    dirs: Record<string, DirContent>
    lastRequestAuth: boolean,
    openPrompt: PromptType,
    openPromptEntry: null | DirEntryData,
}

const PAGE_FETCH_LOCK: { promise: null | Promise<void>, resolver: null | (() => void) } = {
    promise: null,
    resolver: null,
}

const pageIsFetching = () => PAGE_FETCH_LOCK.promise !== null;
const lockPageFetch = () => {
    if (pageIsFetching()) {
        throw new Error("Page fetch is already locked");
    }

    PAGE_FETCH_LOCK.promise = new Promise<void>(resolve => {
        PAGE_FETCH_LOCK.resolver = resolve;
    });
    console.log("LOCKED PAGE");
}

const unlockPageFetch = () => {
    if (!pageIsFetching()) {
        throw Error("Page fetch is not locked");
    }
    console.log("UNLOCKED PAGE")
    PAGE_FETCH_LOCK.promise = null;
    PAGE_FETCH_LOCK.resolver!();
}

const waitForPageFetch = async () => {
    if (PAGE_FETCH_LOCK.promise != null) {
        await PAGE_FETCH_LOCK.promise;
    }
}

export const BrowsePage = () => {
    const { "*": rawPath } = useParams();
    const path = rawPath || "";

    const auth = useAuth();

    const [errors, setErrors] = useState<string[]>([]);

    const [browseContextData, setBrowseContextData] = useState<BrowseContextData>({
        currentPage: "/INITAL_MISSING_PAGE_LOAD",
        pendingPage: path,
        dirs: {},
        lastRequestAuth: false,
        openPrompt: null,
        openPromptEntry: null,
    });

    useEffect(() => {
        if (
            (!pageIsFetching() &&
                (browseContextData.dirs[path] === undefined
                    || browseContextData.currentPage !== path
                    || browseContextData.pendingPage !== null
                    || browseContextData.lastRequestAuth !== auth.isAuthenticated))
        ) {
            lockPageFetch();

            api_json<DirContent>(`/dir/${path}`).then(res => {
                unlockPageFetch(); // This NEEEDS to be outside setBrowse...
                setBrowseContextData(context => {
                    const newContext: BrowseContextData = {
                        ...context,
                        currentPage: path,
                        pendingPage: null,
                        lastRequestAuth: auth.isAuthenticated,
                    };
                    if (res.ok) {
                        newContext.dirs[path] = res.data;
                    } else {
                        setErrors(errors => [...errors, `Failed to load dir ${path} due to ${res.error.title}`])
                    }

                    return newContext;
                })
            })
        }
    }, [path, browseContextData, setBrowseContextData, auth])

    useEffect(() => {
        errors.forEach(console.error);
    }, [errors]);

    const browseContextAccess = useMemo<BrowseContextAccess>(() => ({
        currentDir: () => {
            const pendingPage = browseContextData.pendingPage
            if (pendingPage !== null) {
                const pendingDir = browseContextData.dirs[pendingPage];
                if (pendingDir) {
                    return pendingDir.entries || [];
                }
            }
            return browseContextData.dirs[browseContextData.currentPage]?.entries || []
        },
        currentPage: () => browseContextData.currentPage,
        isPagePending: () => pageIsFetching(),
        refreshPage: async () => {
            setBrowseContextData(data => ({
                ...data,
                pendingPage: path
            }));

            return waitForPageFetch();
        },
        currentHighLight: () => null,
        openPrompt(prompt, entryReference?: string) {
            const dir = this.currentDir();

            let entry = null;
            if (entryReference) {
                if (dir.length === 0) {
                    console.error(`Tried opening ${prompt} prompt but currentDir is empty`);
                    return;
                }
                entry = dir.find(e => e.reference_id === entryReference);
                if (!entry) {
                    console.error(`Tried to create ${prompt} prompt entry with reference ${entryReference} but it is not in current dir`);
                    return;
                }
            }
            setBrowseContextData(data => ({
                ...data,
                openPrompt: prompt,
                openPromptEntry: entry,
            }));
        },
        currentPrompt: () => {
            const { openPrompt, openPromptEntry } = browseContextData;
            return { prompt: openPrompt, entry: openPromptEntry };
        },
        closePrompt: () => {
            setBrowseContextData(data => ({
                ...data,
                openPrompt: null,
                openPromptEntry: null
            }));
        },
        async renameEntry(this, entry: DirEntryData, newName: string) {
            const oldPath = entryPath(entry);

            const res = await api(`/rename/${oldPath}`, {
                method: "post",
                body: JSON.stringify({
                    new_name: newName
                }),
            });
            if (!res.ok) {
                console.error(res.error);
                return res.error;
            }
            await this.refreshPage();

            return null;
        },
        async mkdir(this, relativeName: string) {
            const res = await api(`/mkdir/${path}${relativeName}`, {
                method: "post"
            });
            if (!res.ok) {
                console.error(res.error);
                return res.error;
            }
            await this.refreshPage();

            return null;
        },
        async delete(this, entry: DirEntryData) {
            const res = await api(`/delete/${path}${entry.relative_name}`, {
                method: "post"
            });
            if (!res.ok) {
                console.error(res.error);
                return res.error;
            }
            await this.refreshPage();

            return null;
        },
        async moveEntry(this, entry, chosenDir) {
            const res = await api(`/move/${path}${entry.relative_name}`, {
                method: "post",
                body: JSON.stringify({ new_dir: chosenDir })
            });
            if (!res.ok) {
                console.error(res.error);
                return res.error;
            }
            await this.refreshPage();

            return null;
        },

    }), [browseContextData, path])

    return <BrowseContext value={browseContextAccess}>
        <DirList />
    </BrowseContext>


    /*
    const [dirContent, setDirContent] = useState<DirContent | null>(null);

    const [showMenu, setShowMenu] = useState(false);
    const [fileSelectActive, setFileSelectActive] = useState(false);

    const [activeMeatball, setActiveMeatball] = useState<string | null>(null);

    const [uploadingFiles, setUploadingFiles] = useState<FileuploadStatus[] | null>(null);

    const [contentError, setContentError] = useState<ApiError | null>(null);

    const [showMoveEntry, setShowMoveEntry] = useState(false);

    const loadContent = useCallback(() => {
        api(`/dir/${path}`).then(async resp => {
            if (resp.ok) {
                setDirContent(await resp.json());
                setContentError(null);
            } else {
                setContentError(await resp.json());
            }
        });
    }, [path])

    useEffect(() => {
        loadContent();
    }, [loadContent]);

    const menuRef = useRef<HTMLDivElement>(null);
    useClickAway(menuRef, () => setShowMenu(false));


    const mkdir = useCallback(async () => {
        const dc = dirContent;
        if (!dc) {
            alert("Not ready");
            return;
        }
        const name = prompt("Directory name:");
        if (!name) {
            alert("Invalid name");
            return;
        }
        if (dc.entries.find(e => e.relative_name === name)) {
            alert("File or directory already exists at this path");
            return;
        }
        setDirContent({
            entries: [...dirContent.entries, {
                is_dir: true,
                parent_dir: path,
                is_pending: true,
                mime: null,
                relative_name: name,
                access_key: null,
                has_thumbnail: false,
                is_private_root: false,
            }]
        })

        const resp = await api(`/mkdir/${path}${name}`, { method: "post" });
        if (!resp.ok) {

            console.log("Failed to create dir:", await resp.json());
            alert(`Failed to create directory ${name}!`);
        }
        loadContent();

    }, [dirContent, path, loadContent]);


    const deleteItem = useCallback(async (relativeName: string) => {

        dirContent!.entries.find(e => e.relative_name === relativeName)!.is_pending = true;
        setDirContent({ entries: [...dirContent!.entries] });

        const resp = await api(`/delete/${path}${relativeName}`, { method: "post" });
        if (!resp.ok) {
            console.log("Failed to delete item with error:", await resp.json())
            alert(`Failed to delete item: ${path}${relativeName}`);
        }
        loadContent();
    }, [path, loadContent, dirContent, setDirContent]);

    const renameItem = useCallback(async (relativeName: string, newName: string) => {
        dirContent!.entries.find(e => e.relative_name === relativeName)!.is_pending = true;
        setDirContent({ entries: [...dirContent!.entries] });

        const resp = await api(`/rename/${path}${relativeName}`, {
            method: "post",
            body: JSON.stringify({ new_name: newName }),
        });
        if (!resp.ok) {
            const err = await resp.json();
            console.log("Failed to rename item with error:", err)
            alert(`Failed to rename item ${path}${relativeName}: ${err.detail}`);
        }
        setActiveMeatball(null);
        loadContent();
    }, [path, loadContent, dirContent, setDirContent]);

    const [itemMoving, setItemMoving] = useState<string | null>(null);
    const startMoveItem = useCallback((name: string) => {
        setItemMoving(name);
        setShowMoveEntry(true);
    }, [setItemMoving, setShowMoveEntry])

    const moveItem = useCallback(async (relativeName: string, newDir: string) => {
        const resp = await api(`/move/${path}${relativeName}`, {
            method: "post",
            body: JSON.stringify({ new_dir: newDir }),
        });
        if (!resp.ok) {
            const err = await resp.json();
            console.log("Failed to move item with error:", err)
            alert(`Failed to move item ${path}${relativeName}: ${err.detail}`);
        }
        setActiveMeatball(null);
        loadContent();
    }, [path, loadContent])

    const uploadFiles = async (
        event: React.ChangeEvent<HTMLInputElement>
    ) => {
        setFileSelectActive(false);
        if (!event.target.files) {
            return
        };
        setUploadingFiles(Array.from(event.target.files).map(f => ({ name: f.name, status: "uploading", progess: 0 })));

        try {
            await Promise.all(
                Array.from(event.target.files).map(async file => {
                    const resp = await api(`/init-upload/${path}${file.name}`, {
                        method: "POST",
                    });
                    if (!resp.ok) {
                        const err = await resp.json();
                        console.error(`Failed to upload file ${file.name}:`, err);
                        setUploadingFiles(prev => prev?.map(f => f.name === file.name ? { ...f, status: "failed", error: err.detail } : f) || null);
                        return;
                    }

                    const { upload_url, reference_id } = (await resp.json() as UploadInfo);

                    const upload_resp = await axios.put(upload_url, file, {
                        headers: {
                            "Content-Type": file.type
                        },
                        onUploadProgress: (p) => {
                            const progress = p.progress;
                            if (progress) {
                                setUploadingFiles(prev => prev?.map(f => f.name === file.name ? { ...f, status: "uploading", progess: progress } : f) || null);
                            }
                        }
                    });

                    if (upload_resp.statusText !== "OK") {
                        const err = await upload_resp.data;
                        console.error(`Failed to upload file ${file.name}:`, err);
                        setUploadingFiles(prev => prev?.map(f => f.name === file.name ? { ...f, status: "failed", error: err } : f) || null);
                        return;
                    }
                    const finalize_resp = await api(`/finish-upload/${path}${file.name}?reference_id=${reference_id}`, { method: "post" });
                    if (!finalize_resp.ok) {
                        console.error(`Failed to finalize file upload`);
                    }
                    setUploadingFiles(prev => prev?.map(f => f.name === file.name ? { ...f, status: "finished" } : f) || null);
                    loadContent();
                }

                )
            );
        } catch (e) {
            console.error("Failed to upload files:", e);
        }
    };
    return <>
        {showMoveEntry && <Popover><DirSelector onSelect={(p) => {
            setShowMoveEntry(false);
            if (p !== null && itemMoving != null) {
                moveItem(itemMoving, p);
            }
        }} /></Popover>}
        {!dirContent && !contentError && <div className="text-lg text-white flex-1 flex justify-center items-center">loading</div>}
        {dirContent && dirContent.entries.length === 0 && <div className="text-lg text-white flex-1 flex justify-center items-center">No items in this directory. Try upload a file or creating a directory.</div>}
        {contentError && <div className="text-white flex-1 flex flex-col justify-center items-center">
            <p className="text-xl">{contentError.status} {contentError.title}</p>
            <p className="text-base">{contentError.detail}</p>
        </div>}
        <div className="flex-1" onClick={() => setActiveMeatball(null)}>
            <div className="flex flex-col items-center md:items-start md:flex-row md:flex-wrap">
                {dirContent && dirContent.entries.map(e =>
                    <DirEntry
                        key={e.parent_dir + "/" + e.relative_name}
                        entry={e}
                        dir_path={path}
                        activeMeatball={e.relative_name === activeMeatball}
                        setActiveMeatball={() => setActiveMeatball(e.relative_name)}
                        stopActiveMeatball={() => setActiveMeatball(null)}
                        deleteItem={deleteItem}
                        renameItem={renameItem}
                        startMoveItem={startMoveItem}
                    />)}
            </div>
        </div>
        {auth.isAuthenticated &&
            <div className="flex flex-row-reverse sticky bottom-0 w-full right-0 ">
                <div
                    className="flex flex-col w-fit items-end p-8"
                    ref={menuRef}
                    onMouseLeave={() => setShowMenu(false)}
                >
                    {(showMenu || fileSelectActive) && <div className="flex flex-col w-40 my-4">
                        <button className="bg-gray-300 hover:bg-gray-400 cursor-pointer px-5 py-2 my-1 rounded" onClick={mkdir}>Make directory</button>
                        <input
                            id="uploads"
                            type="file"
                            className="hidden"
                            multiple
                            onChange={uploadFiles}
                            onClick={() => setFileSelectActive(true)}
                        />

                        <label
                            htmlFor="uploads"
                            className="bg-gray-300 hover:bg-gray-400 cursor-pointer px-5 py-2 my-1 rounded"
                        >Upload files</label>
                    </div>}
                    <div
                        className={`
                            w-20 h-20 bg-amber-300 hover:bg-amber-400 
                            rounded-full hover:cursor-pointer flex 
                            justify-center items-center text-6xl select-none
                            transition-all
                            ${showMenu ? "rotate-45" : ""}
                        `}
                        onMouseEnter={() => setShowMenu(true)}
                        onClick={() => setShowMenu(show => !show)}

                    >+</div>
                </div>
            </div>
        }
        {uploadingFiles && uploadingFiles.length > 0 && <FileUploadStatus files={uploadingFiles} clear={() => setUploadingFiles(null)} />}
    </>
    */
}
/*
type DirEntryProps = {
    entry: DirEntryData;
    dir_path: string;
    activeMeatball: boolean;
    setActiveMeatball: () => void;
    stopActiveMeatball: () => void;
    deleteItem: (relativeName: string) => void;
    renameItem: (relativeName: string, newName: string) => void;
    startMoveItem: (relativeName: string) => void;
}

const DirEntry = (props: DirEntryProps) => {
    const { entry, dir_path, activeMeatball, setActiveMeatball, stopActiveMeatball, deleteItem, renameItem, startMoveItem: moveItem } = props;

    const auth = useAuth();

    const location = useLocation();

    const isHighlighted = location.state?.highlight === entry.relative_name;

    const selfRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (isHighlighted) {
            setTimeout(() => {
                selfRef.current?.scrollIntoView({ behavior: "smooth", block: "center" });
            }, 100)
        }
    }, [isHighlighted])

    const [meatballHover, setMeatballHover] = useState(false);

    const [thumbnail, setThumbnail] = useState<string | null>(null);

    useEffect(() => {
        if (entry.has_thumbnail) {
            api(`/thumbnail/${entry.parent_dir}/${entry.relative_name}`).then(async (resp) => {
                if (resp.ok) {
                    const blob = await resp.blob();
                    setThumbnail(URL.createObjectURL(blob));
                }
            });
        }
    }, [entry.relative_name, entry.parent_dir, entry.has_thumbnail])


    const createPublicLink = useCallback((duration: number) => {
        api(`/access_key/${dir_path}${entry.relative_name}?duration=${duration}`, { method: "post" }).then(async (resp) => {
            if (!resp.ok) {
                alert("Creating public link failed")
                console.error(await resp.json())
                return
            }
            const { key } = await resp.json()
            window.open(window.location.origin + "/file/" + dir_path + entry.relative_name + `?access_key=${key}`);

        });
    }, [entry, dir_path]);



    const content = <div ref={selfRef}
        className={`
            rounded-md w-full h-full bg-amber-50 
            flex flex-row justify-between 
            ${!meatballHover ? "hover:bg-amber-100" : ""} 
            ${isHighlighted ? "outline-amber-500 outline-4 outline-solid scrollToMe" : ""} 
            ${(entry.is_pending || !isOnCurrentPath) ? "opacity-50 pointer-events-none" : ""}
        `} >
        <div className="flex flex-row items-center m-2 max-w-36 max-h-20">
            {thumbnail && <Thumbnail entry={entry} size="large" />}
            {!thumbnail && !entry.is_dir && entry.mime && <Icon  {...getFileTypeIconProps({ extension: entry.mime?.split("/")[1], size: 96 })} />}
            {!thumbnail && !entry.is_dir && !entry.mime && <Icon {...getFileTypeIconProps({ type: FileIconType.genericFile, size: 96 })} />}
            {entry.is_dir && entry.is_private_root && <img src="/locked-folder.svg" className="h-24"></img>}
            {entry.is_dir && !entry.is_private_root && <Icon {...getFileTypeIconProps({ type: FileIconType.folder, size: 96 })} />}
        </div>
        <div className="flex h-full flex-col items-end relative">
            {<div className={`overflow-hidden hover:bg-gray-200 rounded-2xl px-1 m-1 ${(!auth.isAuthenticated || entry.is_private_root) ? "invisible" : ""}`}
                onMouseEnter={() => setMeatballHover(true)}
                onMouseLeave={() => setMeatballHover(false)}
                onClick={(e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    setActiveMeatball();
                }}
            >
                <img src={meatball} width={30} style={{ marginTop: -4, marginBottom: -4 }} />
            </div>}

            {activeMeatball && <div className="w-36 absolute -right-36 top-0 z-30 rounded-2xl">
                <button className="h-12 w-full bg-gray-300 hover:bg-gray-400" onClick={(e) => {
                    e.stopPropagation();
                    e.preventDefault();
                    deleteItem(entry.relative_name);
                }}>Delete</button>
                <button className="h-12 w-full bg-gray-300 hover:bg-gray-400" onClick={(e) => {
                    e.stopPropagation();
                    e.preventDefault();
                    const newName = prompt("Enter new name:", entry.relative_name);
                    if (newName) {
                        renameItem(entry.relative_name, newName);
                    }
                }}>Rename</button>
                <button className="h-12 w-full bg-gray-300 hover:bg-gray-400" onClick={(e) => {
                    e.stopPropagation();
                    e.preventDefault();
                    stopActiveMeatball();
                    moveItem(entry.relative_name);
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
                    createPublicLink(duration);
                }}>Create public link</button>}
            </div>}
            <p className="mx-3 mb-3 text-wrap wrap-break-word max-w-36 line-clamp-2 text-ellipsis">{entry.relative_name}</p>
        </div>
    </div>

    if (entry.is_dir) {
        return <Link className="m-4 w-10/12 md:w-72 h-24" to={entry.relative_name + "/"}>{content}</Link>
    } else {
        const access_key_part = entry.access_key ? `?access_key=${entry.access_key}` : "";
        const parent_part = entry.parent_dir ? `/${entry.parent_dir}` : "";
        return <a className="m-4 w-10/12 md:w-72 h-24" href={`/file${parent_part}/${entry.relative_name}${access_key_part}`}>{content}</a>;
    }
}

const FileUploadStatus = (props: { files: FileuploadStatus[], clear: () => void }) => {
    const { files, clear } = props;


    return <div className="absolute bottom-0 left-0 m-10">
        <div className="bg-gray-300 rounded-xl p-4">
            <div className="flex flex-row justify-between items-center mb-2">
                <h2 className="text-lg font-bold mb-2">Uploading files</h2>
                {files.every(f => f.status !== "uploading") && <button className="px-2 py-1 bg-gray-400 hover:bg-gray-500 rounded" onClick={clear}>X</button>}
            </div>
            <ul>
                {files.map((file, index) => (
                    <li key={index} className="mb-1">
                        {file.name} - {file.status === "finished" ? "Finished" : (file.status === "failed" ? `Failed: ${file.error}` : <>Uploading {(file.progess * 100).toFixed(0)}%</>)}
                    </li>
                ))}
            </ul>
        </div>
    </div>
}*/