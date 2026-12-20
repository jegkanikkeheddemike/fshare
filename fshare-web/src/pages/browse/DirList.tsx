import { useContext } from "react"
import { BrowseContext } from "./BrowseContext"
import { DirEntry } from "./DirEntry";
import { RenamePrompt } from "./actions/RenamePrompt";
import { UploadMenu } from "./UploadMenu";
import { MkdirPrompt } from "./actions/MkdirPrompt";
import { DeletePrompt } from "./actions/DeletePrompt";
import { MovePrompt } from "./actions/MovePrompt";

export const DirList = () => {
    const browse = useContext(BrowseContext)!;

    const prompt = browse.currentPrompt();

    return <>
        <div className="flex-1">
            <div className="flex flex-col items-center md:items-start md:flex-wrap md:flex-row">
                {browse.currentDir().map(e => <DirEntry key={e.reference_id} entry={e} />)}
            </div>

            {prompt && <>
                {prompt.prompt === "rename" && <RenamePrompt entry={prompt.entry!} />}
                {prompt.prompt === "mkdir" && <MkdirPrompt />}
                {prompt.prompt === "delete" && <DeletePrompt entry={prompt.entry!} />}
                {prompt.prompt === "move" && <MovePrompt entry={prompt.entry!} />}
            </>}
        </div>
        <UploadMenu />
    </>
}