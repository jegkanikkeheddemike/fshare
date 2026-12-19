import { Spinner } from "@fluentui/react-components"
import { InputPrompt } from "../../../components/InputPrompt"
import { useCallback, useContext, useState } from "react"
import { BrowseContext, type DirEntryData } from "../BrowseContext"

export type RenamePromptProps = {
    entry: DirEntryData,
}
export const DeletePrompt = (props: RenamePromptProps) => {
    const { entry } = props;
    const browse = useContext(BrowseContext)!;

    const [loading, setLoading] = useState(false);

    const deleteEntry = useCallback(() => {
        setLoading(true);
        browse.delete(entry).then(() => {
            setLoading(false);
            browse.closePrompt();
        })
    }, [browse, entry]);

    return <InputPrompt
        title={`Delete ${entry.relative_name}?`}
        onConfirm={deleteEntry}
        onCancel={browse.closePrompt} >
        <form onSubmit={e => {
            e.preventDefault();
            deleteEntry();
        }} className="flex flex-col items-center p-2">
            <p>Are you sure you want to delete {entry.relative_name}?</p>
            {loading && <Spinner className="ml-3 p-2" size="extra-tiny" />}
            <input type="submit" className="hidden"></input>
        </form>
    </InputPrompt>
}