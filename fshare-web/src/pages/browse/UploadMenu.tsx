import { useCallback, useContext, useRef, useState } from "react";
import { useClickAway } from "../../shared/useClickAway";
import { useAuth } from "react-oidc-context";
import { BrowseContext } from "./BrowseContext";
import {
    Button,
    Toast,
    ToastBody,
} from "@fluentui/react-components";

export const UploadMenu = () => {
    const auth = useAuth();
    const [fileSelectActive, setFileSelectActive] = useState(false);

    const browse = useContext(BrowseContext)!;

    const menuRef = useRef<HTMLDivElement>(null);
    const [showMenu, setShowMenu] = useState(false);
    useClickAway(menuRef, () => setShowMenu(false));

    const fileInputRef = useCallback((node: HTMLInputElement | null) => {
        if (!node) {
            return;
        }
        const handleCancel = () => {
            setFileSelectActive(false);
        }
        node.addEventListener("cancel", handleCancel);
        return () => {
            node.removeEventListener("cancel", handleCancel);
        }
    }, [setFileSelectActive]);

    return <>
        {auth.isAuthenticated &&
            <div className="sticky bottom-0 z-40 flex flex-row-reverse pointer-events-none">
                <div
                    className="flex flex-col w-fit items-end p-8 pointer-events-auto"
                    ref={menuRef}
                    onMouseLeave={() => setShowMenu(false)}
                >
                    {(showMenu || fileSelectActive) && <div className="flex flex-col w-40 my-4">
                        <button className="bg-amber-50 hover:bg-amber-100 shadow-md shadow-amber-900 cursor-pointer px-5 py-2 my-1 rounded-md" onClick={() => browse.openPrompt("mkdir")}>Make directory</button>
                        <input
                            ref={fileInputRef}
                            id="uploads"
                            type="file"
                            className="hidden"
                            multiple
                            onChange={e => {
                                setFileSelectActive(false);
                                const files = e.target.files;
                                if (!files) {
                                    return
                                }
                                browse.uploadFiles([...files])
                            }}
                            onClick={() => setFileSelectActive(true)}
                        />

                        <label
                            htmlFor="uploads"
                            className="bg-amber-50 hover:bg-amber-100 shadow-md shadow-amber-900 cursor-pointer px-5 py-2 my-1 rounded-md"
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
    </>
}



export const UploadsToast = ({ dismiss }: { dismiss: () => void }) => {

    const browse = useContext(BrowseContext)!;
    return (
        <Toast className="bg-amber-50" >
            <ToastBody className="bg-amber-50 p-3 rounded-md shadow-amber-900 shadow-md min-w-96 max-h-96 overflow-y-scroll">
                <div className="flex flex-row  justify-between items-end">
                    <h3 className="text-lg">Uploading</h3>
                    {browse.currentUploads().every(u => u.status !== "uploading") && <Button
                        onClick={dismiss}
                        className="bg-amber-100 hover:bg-amber-200 px-3 py-2 rounded-sm outline-sm outline-amber-900"
                    >Dismiss</Button>}
                </div>
                {browse.currentUploads().map(f => <div key={f.name}>
                    {f.name} {f.status} {f.error ? f.error : `${(f.progess * 100).toFixed(0)}%`}

                </div>)}
            </ToastBody>
        </Toast>
    );
}