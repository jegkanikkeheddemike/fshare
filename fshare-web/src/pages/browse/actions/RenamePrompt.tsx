import { Input, Spinner } from "@fluentui/react-components"
import { InputPrompt } from "../../../components/InputPrompt"
import { useCallback, useContext, useState } from "react"
import { BrowseContext, type DirEntryData } from "../BrowseContext"

export type RenamePromptProps = {
    entry: DirEntryData,
}
export const RenamePrompt = (props: RenamePromptProps) => {
    const { entry } = props;
    const browse = useContext(BrowseContext)!;

    const [newName, setNewName] = useState(entry.relative_name);

    const [loading, setLoading] = useState(false);

    const rename = useCallback(() => {
        console.log(newName);
        setLoading(true);
        browse.renameEntry(entry, newName).then(() => {
            setLoading(false);
            browse.closePrompt();
        })
    }, [newName, browse, entry]);

    return <InputPrompt
        title={`Rename ${entry.relative_name}`}
        onConfirm={rename}
        onCancel={browse.closePrompt} >
        <form onSubmit={e => {
            e.preventDefault();
            rename();
        }} className="flex flex-row p-2">
            <Input
                className="bg-amber-100 rounded-sm shadow-sm shadow-amber-900 p-2 overflow-hidden"
                value={newName}
                onChange={(e) => setNewName(e.target.value)}
            />
            {loading && <Spinner className="ml-3 p-2" size="extra-tiny" />}
            <input type="submit" className="hidden"></input>
        </form>
    </InputPrompt>
}