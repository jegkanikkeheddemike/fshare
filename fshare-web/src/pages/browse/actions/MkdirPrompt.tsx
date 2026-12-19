import { Input, Spinner } from "@fluentui/react-components"
import { InputPrompt } from "../../../components/InputPrompt"
import { useCallback, useContext, useState } from "react"
import { BrowseContext } from "../BrowseContext"


export const MkdirPrompt = () => {
    const browse = useContext(BrowseContext)!;

    const [dirName, setDirName] = useState("");

    const [loading, setLoading] = useState(false);

    const mkdir = useCallback(() => {
        console.log(dirName);
        setLoading(true);
        browse.mkdir(dirName).then(() => {
            setLoading(false);
            browse.closePrompt();
        })
    }, [dirName, browse,]);

    return <InputPrompt
        title={`Make directory`}
        onConfirm={mkdir}
        onCancel={browse.closePrompt} >
        <form onSubmit={e => {
            e.preventDefault();
            mkdir();
        }} className="flex flex-row p-2">
            <Input
                className="bg-amber-100 rounded-sm shadow-sm shadow-amber-900 p-2 overflow-hidden"
                value={dirName}
                onChange={(e) => setDirName(e.target.value)}
            />
            {loading && <Spinner className="ml-3 p-2" size="extra-tiny" />}
            <input type="submit" className="hidden"></input>
        </form>
    </InputPrompt>
}