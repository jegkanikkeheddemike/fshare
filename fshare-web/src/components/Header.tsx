import type { ReactNode } from "react";
import { useAuth } from "react-oidc-context";
import { Link, useLocation } from "react-router";
import { SearchBar } from "./Searchbar";
import { Spinner } from "@fluentui/react";

export const Header = () => {
    const auth = useAuth();

    const location = useLocation();

    const browse_links: ReactNode[] = ["/"];
    if (location.pathname.startsWith("/browse/")) {
        const subs = decodeURI(window.location.pathname).split("/");
        subs.pop()
        subs.shift()
        subs.shift()

        if (subs.length > 0) {
            let c_link = "/browse/";

            for (let i = 0; i < subs.length; i++) {
                c_link += subs[i] + "/"
                browse_links.push(<Link key={c_link} to={c_link}>{subs[i]}</Link>)
                browse_links.push(<span key={c_link + "/"}>/</span>)
            }
        }
    }

    return <div className="w-dvw sticky top-0 z-50 h-20 bg-yellow-400 flex flex-row justify-between">
        <div className="hidden h-full md:flex items-center">
            <Link to="/browse/" className="hidden lg:inline">
                <header className="text-3xl p-3">File share!</header>
            </Link>
            {location.pathname.startsWith("/browse/") && <h1 className="ml-2 text-2xl text-ellipsis">
                {browse_links}
            </h1>}

        </div>
        <div className="w-full md:w-fit h-full flex flex-row items-center justify-between md:justify-start">
            <SearchBar />
            {!auth.isAuthenticated && !auth.isLoading &&
                <button className="w-24 h-10 px-4 py-2 mr-3 rounded bg-gray-500  hover:bg-gray-600 hover:cursor-pointer" onClick={() => {
                    auth.signinRedirect({ state: { returnTo: window.location.pathname } })
                }}>
                    Login
                </button>
            }
            {auth.isLoading && <div className="w-24 h-10 px-4 py-2 mr-3 rounded bg-gray-500  hover:bg-gray-600 flex flex-row justify-center items-center">
                <Spinner/>
                </div>}
            {auth.isAuthenticated && !auth.isLoading &&<button className="w-24 h-10 px-4 py-2 mr-3 rounded bg-gray-500  hover:bg-gray-600 hover:cursor-pointer" onClick={() => {
                if (location.pathname.startsWith(encodeURI("/browse/My Files")) || location.pathname.startsWith(encodeURI("/browse/My Groups"))) {
                    auth.signoutRedirect({ post_logout_redirect_uri: window.location.origin + "/browse/" })
                } else {
                    auth.signoutRedirect({ post_logout_redirect_uri: window.location.toString() })
                }
            }}>
                Log out
            </button>}
        </div>
    </div>
}