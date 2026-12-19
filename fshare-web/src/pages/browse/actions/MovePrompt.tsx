import { Spinner } from "@fluentui/react";
import { InputPrompt } from "../../../components/InputPrompt"
import { useCallback, useContext, useState } from "react"
import { BrowseContext, type DirEntryData } from "../BrowseContext"
import { DirSelector } from "../../../components/PathSelector"

export type MovePromptProps = {
    entry: DirEntryData,
}
export const MovePrompt = (props: MovePromptProps) => {
    const { entry } = props;
    const browse = useContext(BrowseContext)!;

    const [loading, setLoading] = useState(false);
    const [chosenDir, setChosenDir] = useState<string | null>(null);

    const getChosenEntry = useCallback((newDir: string) => {
        setChosenDir(newDir);
    }, [setChosenDir]);

    const moveEntry = useCallback(() => {
        if (chosenDir === null) {
            return;
        }
        console.log("NOW MOVING");
        setLoading(true);
        browse.moveEntry(entry, chosenDir).then(() => {
            setLoading(false);
            browse.closePrompt();
        })
    }, [browse, chosenDir, entry])

    return <InputPrompt
        title={`Rename ${entry.relative_name}`}
        onConfirm={moveEntry}
        onCancel={browse.closePrompt} >

        <DirSelector onSelect={getChosenEntry} />
        <Spinner className={loading ? "" : "invisible"} />
    </InputPrompt>
}