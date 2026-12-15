import { useContext } from "react"
import { BrowseContext } from "./BrowseContext"
import { DirEntry } from "./DirEntry";

export const DirList = () => {
    const browse = useContext(BrowseContext)!;

    return <div className="flex-1" onClick={() => {
        // When click away, we should do:
        browse.setMeatball(null);
    }}>
        <div className="flex flex-col items-center md:items-start md:flex-wrap md:flex-row">
            {browse.currentDir().map(e => <DirEntry key={e.reference_id} entry={e} />)}
        </div>
    </div>
}