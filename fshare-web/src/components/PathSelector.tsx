import { useCallback, useEffect, useState } from "react";
import { api_raw } from "../api";
import { Spinner } from "@fluentui/react";

export type PathSelectorProps = {
    onSelect: (path: string) => void
}

type DirTree = {
    name: string;
    children: DirTree[]
}

export const DirSelector = (props: PathSelectorProps) => {
    const { onSelect } = props;

    const [tree, setTree] = useState<null | DirTree>(null);
    const [selected, setSelected] = useState<null | string>(null);

    const select = useCallback((newDir: string) => {
        setSelected(newDir);
        onSelect(newDir);
    }, [setSelected, onSelect]);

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
            {tree && <SubTree tree={tree} select={select} pathSum="" selected={selected} />}
            {!tree && <Spinner />}
        </div>
    </div>
}

const SubTree = (props: { tree: DirTree, pathSum: string, selected: string | null, select: (path: string) => void }) => {
    const { tree, select, pathSum, selected } = props;

    const ownFullName = (pathSum + "/" + tree.name).split("/").filter(p => p).join("/");

    return <div className="ml-1 p-1 pr-0 border-l-2 border-amber-100 border-solid hover:cursor-pointer">
        <p className={`
                pl-2 italic underline 
                rounded-md 
                hover:bg-amber-100 
                ${selected === ownFullName ? "bg-amber-100 hover:bg-amber-200" : ""}`}
            onClick={() => select(ownFullName)}>/{tree.name}</p>

        {tree.children.map(t => <SubTree key={t.name} tree={t} pathSum={ownFullName} select={select} selected={selected} />)}
    </div>
}