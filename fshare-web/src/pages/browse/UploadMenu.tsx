import { useContext, useRef, useState } from "react";
import { useClickAway } from "../../shared/useClickAway";
import { useAuth } from "react-oidc-context";
import { BrowseContext } from "./BrowseContext";

export const UploadMenu = () => {
    const auth = useAuth();
    const [fileSelectActive, setFileSelectActive] = useState(false);

    const browse = useContext(BrowseContext)!;

    const menuRef = useRef<HTMLDivElement>(null);
    const [showMenu, setShowMenu] = useState(false);
    useClickAway(menuRef, () => setShowMenu(false));

    return <>
        {auth.isAuthenticated &&
            <div className="sticky bottom-0 z-50 flex flex-row-reverse w-full">
                <div
                    className="flex flex-col w-fit items-end p-8"
                    ref={menuRef}
                    onMouseLeave={() => setShowMenu(false)}
                >
                    {(showMenu || fileSelectActive) && <div className="flex flex-col w-40 my-4">
                        <button className="bg-gray-300 hover:bg-gray-400 cursor-pointer px-5 py-2 my-1 rounded" onClick={() => browse.openPrompt("mkdir")}>Make directory</button>
                        <input
                            id="uploads"
                            type="file"
                            className="hidden"
                            multiple
                            onChange={console.log}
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
    </>
}