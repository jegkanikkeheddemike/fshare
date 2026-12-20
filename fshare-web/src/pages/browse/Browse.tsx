import { useEffect, useMemo, useState } from "react";
import { useLocation, useParams } from "react-router";
import { api_json, api } from "../../api";
import { BrowseContext, entryPath, type BrowseContextAccess, type DirContent, type DirEntryData, type FileuploadStatus, type PromptType } from "./BrowseContext";
import { DirList } from "./DirList";
import { useAuth } from "react-oidc-context";
import { Toaster, useToastController } from "@fluentui/react-components";
import { UploadsToast } from "./UploadMenu";
import axios from "axios";
import { usePageLock } from "./pagelock";


type UploadInfo = {
    reference_id: string;
    upload_url: string;
}

const TOASTER_ID = "browse-toaster";
const UPLOAD_TOAST_ID = "upload-toast";


type BrowseContextData = {
    currentPage: string,
    pendingPage: string | null,
    dirs: Record<string, DirContent>
    lastRequestAuth: boolean,
    openPrompt: PromptType,
    openPromptEntry: null | DirEntryData,
    uploads: FileuploadStatus[]
}

export const BrowsePage = () => {
    const { "*": rawPath } = useParams();
    const path = rawPath || "";

    const auth = useAuth();
    const location = useLocation();

    const { pageIsFetching, lockPageFetch, unlockPageFetch, waitForPageFetch } = usePageLock();

    const [errors, setErrors] = useState<string[]>([]);

    const { dispatchToast, dismissToast } = useToastController(TOASTER_ID);

    const [browseContextData, setBrowseContextData] = useState<BrowseContextData>({
        currentPage: "",
        pendingPage: path,
        dirs: {},
        lastRequestAuth: false,
        openPrompt: null,
        openPromptEntry: null,
        uploads: []
    });

    useEffect(() => {
        const pageCache = localStorage.getItem(`PAGE_CACHE/${auth.user?.profile.sub}`);
        if (pageCache) {
            try {
                const cache = JSON.parse(pageCache);
                setBrowseContextData(data => ({
                    ...data,
                    dirs: cache
                }));
            } catch (error) {
                console.error("FAILED TO GET CACHE:", error);
            }
        }
    }, [auth, setBrowseContextData])

    useEffect(() => {
        if (Object.keys(browseContextData.dirs).length > 0) {
            const newCache = JSON.stringify(browseContextData.dirs);
            localStorage.setItem(`PAGE_CACHE/${auth.user?.profile.sub}`, newCache);
        }
    }, [auth, browseContextData])

    useEffect(() => {
        if (
            (!pageIsFetching() &&
                (browseContextData.dirs[path] === undefined
                    || browseContextData.currentPage !== path
                    || browseContextData.pendingPage !== null
                    || browseContextData.lastRequestAuth !== auth.isAuthenticated))
        ) {
            lockPageFetch();

            // Force a rerender
            setBrowseContextData(data => ({ ...data }));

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
            }).catch(fatalErr => {
                setErrors(e => [...e, fatalErr]);
            })
        }
    }, [path, browseContextData, setBrowseContextData, auth, pageIsFetching, lockPageFetch, unlockPageFetch])

    useEffect(() => {
        errors.forEach(console.error);
    }, [errors]);

    const browseContextAccess = useMemo<BrowseContextAccess>(() => ({
        currentPage: () => {
            return path;
        },
        currentDir(this) {
            const nextPathDir = browseContextData.dirs[path]
            if (nextPathDir) {
                return nextPathDir.entries;
            }

            return browseContextData.dirs[browseContextData.currentPage]?.entries || [];
        },
        isPagePending: () => pageIsFetching(),
        refreshPage: async () => {
            setBrowseContextData(data => ({
                ...data,
                pendingPage: path
            }));

            return waitForPageFetch();
        },
        currentHighLight: () => location.state?.highlight || null,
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
        async uploadFiles(files) {
            const newFileProgess: FileuploadStatus[] = files.map(file => ({
                name: file.name,
                status: "uploading",
                progess: 0,
            }));
            setBrowseContextData(data => ({
                ...data,
                uploads: [...data.uploads, ...newFileProgess],
            }));

            const uploadInits = await Promise.all(files.map(f => api_json<UploadInfo>(`/init-upload/${path}${f.name}`, { method: "post" })));

            uploadInits.forEach(async (init, i) => {
                const file = files[i];
                if (!init.ok) {
                    setBrowseContextData(data => ({
                        ...data,
                        uploads: data.uploads.map(p => p.name === file.name ? ({ ...p, error: `${init.error.title}`, status: "failed" }) : (p))
                    }));
                    return;
                }
                const res = await axios.put(init.data.upload_url, file, {
                    headers: {
                        "Content-Type": file.type
                    },
                    onUploadProgress: (e) => {
                        if (e.progress) {
                            setBrowseContextData(data => ({
                                ...data,
                                uploads: data.uploads.map(p => p.name === file.name ? ({ ...p, progess: e.progress! }) : (p))
                            }))
                        }
                    }
                });
                if (res.statusText == "OK") {

                    const finishRes = await api(`/finish-upload/${path}${file.name}`, {
                        method: "post",
                    });
                    if (finishRes.ok) {
                        setBrowseContextData(data => ({
                            ...data,
                            uploads: data.uploads.map(p => p.name === file.name ? ({ ...p, status: "finished" }) : (p))
                        }));
                        this.refreshPage();
                    } else {
                        setBrowseContextData(data => ({
                            ...data,
                            uploads: data.uploads.map(p => p.name === file.name ? ({ ...p, status: "failed", error: finishRes.error.title }) : (p))
                        }));
                    }
                } else {

                    setBrowseContextData(data => ({
                        ...data,
                        uploads: data.uploads.map(p => p.name === file.name ? ({ ...p, status: "failed" }) : (p))
                    }));
                }

            });



            dispatchToast(<UploadsToast dismiss={() => {
                dismissToast(UPLOAD_TOAST_ID);
                setBrowseContextData(data => ({ ...data, uploads: data.uploads.filter(u => u.status === "uploading") }))
            }} />, {
                toastId: UPLOAD_TOAST_ID,
                timeout: -1
            })
        },
        currentUploads() {
            return browseContextData.uploads;
        },
    }), [browseContextData, path, dispatchToast, dismissToast, location, pageIsFetching, waitForPageFetch])

    return <BrowseContext value={browseContextAccess}>
        <DirList />
        <Toaster toasterId={TOASTER_ID} position="bottom-start" pauseOnHover />
    </BrowseContext>


}