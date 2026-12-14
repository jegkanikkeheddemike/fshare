import { useCallback, useEffect, useRef, useState } from "react"
import { api } from "../api";
import { type DirEntry } from "../shared/DirEntry";
import { Link } from "react-router";
import { Spinner } from "@fluentui/react";
import { useClickAway } from "../shared/useClickAway";
import { Thumbnail } from "./Thumbnail";

export const SearchBar = () => {

    const [query, setQuery] = useState("");
    const queryRef = useRef(query);
    const [showResults, setShowResults] = useState(false);

    useEffect(() => {
        queryRef.current = query;
    }, [query])

    const [loadingCount, setLoadingCount] = useState(0);
    const isLoading = loadingCount > 0;

    const [searchResult, setSearchResult] = useState<DirEntry[]>([]);

    const searchContainterRef = useRef<HTMLDivElement | null>(null);

    const removeResultFocus = useCallback(() => {
        setShowResults(false);
    }, [setShowResults])
    useClickAway(searchContainterRef, removeResultFocus);


    useEffect(() => {
        setTimeout(async () => {
            // Wait 100 ms, then check if the search query is still the same
            // if yes, then send request
            if (query !== queryRef.current) {
                console.log("QUERY HAS CHANGED. ABORT!!");
                return;
            }

            if (!query) {
                console.log("QUERY IS NOTHING BURGER. IGNORE!");
                setSearchResult([]);
                return;
            }

            setLoadingCount(c => c + 1);
            try {

                const resp = await api(`/search?q=${query}`);
                if (!resp.ok) {
                    console.error("SEARCH ERROR", resp);
                    return;
                }
                const { entries } = await resp.json();
                setSearchResult(entries);
                setShowResults(true);
            } catch (error) {
                console.error(error);
            } finally {
                setLoadingCount(c => c - 1);
            }
        }, 100);
    }, [query, setLoadingCount, setSearchResult]);

    return <div className="mx-5 flex flex-row h-full items-center">
        <div className="relative h-14 flex w-fulls flex-row items-center" ref={searchContainterRef}>
            <input
                className="p-3 bg-amber-50 h-full md:min-w-80 rounded outline-solid outline-amber-500 outline-0 focus:outline-2"
                onChange={i => setQuery(i.target.value)} placeholder="search files..."
                onFocus={() => setShowResults(true)}
            />
            <Spinner className={"absolute right-3 " + (isLoading ? "" : " invisible")} />
            {searchResult.length > 0 && showResults &&
                <div
                    className="absolute left-0 max-w-80 md:max-w-96  w-fit top-full bg-amber-50 my-1 z-50 p-1 overflow-y-scroll max-h-96 rounded-md"
                    onClick={() => setShowResults(false)}
                >
                    {searchResult.map(r => <Link key={r.parent_dir+"/"+r.relative_name} to={r.is_dir ? `/browse/${r.parent_dir}/${r.relative_name}/` : `/browse/${r.parent_dir}/`}
                        id={r.parent_dir + "/" + r.relative_name}
                        state={{ highlight: r.relative_name }}
                    >
                        <div className="p-1 my-1 border-2 border-black border-solid hover:bg-amber-100 flex flex-row">
                            <div className="flex flex-col justify-between w-full">

                                <p className="mr-2 text-wrap max-w-56 md:max-w-72">
                                    {r.relative_name}
                                </p>
                                <p className="text-sm text-gray-700 italic">
                                    /{r.parent_dir ? r.parent_dir + "/" : ""}
                                    {r.is_dir && <>{r.relative_name}/</>}
                                </p>
                            </div>
                            <Thumbnail entry={r} size="small" />
                        </div>
                    </Link>
                    )}
                </div>
            }
        </div>
    </div>
}

