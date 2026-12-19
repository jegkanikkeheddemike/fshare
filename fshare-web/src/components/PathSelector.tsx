import { useEffect, useState } from "react";
import { api_raw } from "../api";
import { Spinner } from "@fluentui/react";

export type PathSelectorProps = {
    onSelect: (path: string | null) => void
}

type DirTree = {
    name: string;
    children: DirTree[]
}

export const DirSelector = (props: PathSelectorProps) => {
    const { onSelect } = props;

    const [tree, setTree] = useState<null | DirTree>(null);
    useEffect(() => {
        api_raw("/tree").then(async r => {
            if (!r.ok) {
                console.error("TODO: Handle tree fetch error");
                return;
            }
            setTree(await r.json());
        })
    }, [setTree])

    return <div className="p-4">
        <h3 className="text-2xl">Select dir</h3>
        <div>
            {tree && <SubTree tree={tree} onSelect={onSelect} pathSum="" />}
            {!tree && <Spinner />}
            <button className="hover:bg-amber-200 hover:cursor-pointer p-2 rounded-md" onClick={() => onSelect(null)}>Cancel</button>
        </div>
    </div>
}

const SubTree = (props: { tree: DirTree, pathSum: string, onSelect: (path: string) => void }) => {
    const { tree, onSelect, pathSum } = props;

    const ownFullName = (pathSum + "/" + tree.name).split("/").filter(p => p).join("/");

    return <div className="ml-1 p-1 border-l-2 border-amber-100 border-solid hover:cursor-pointer">
        <p className="pl-2 italic underline hover:bg-amber-200 rounded-md" onClick={() => onSelect(ownFullName)}>/{tree.name}</p>

        {tree.children.map(t => <SubTree key={t.name} tree={t} pathSum={ownFullName} onSelect={onSelect} />)}
    </div>
}