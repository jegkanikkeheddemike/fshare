import { useCallback, useRef } from "react";





type PageLock = { promise: null | Promise<void>, resolver: null | (() => void) }

export const usePageLock = () => {
    const lockRef = useRef<PageLock>({
        promise: null,
        resolver: null,
    });

    const pageIsFetching = useCallback(() => lockRef.current.promise !== null, [lockRef]);

    const lockPageFetch = useCallback(() => {
        if (pageIsFetching()) {
            throw new Error("Page fetch is already locked");
        }

        lockRef.current.promise = new Promise<void>(resolve => {
            lockRef.current.resolver = resolve;
        });
        console.log("LOCKED PAGE");
    }, [lockRef, pageIsFetching])

    const unlockPageFetch = useCallback(() => {
        if (!pageIsFetching()) {
            throw Error("Page fetch is not locked");
        }
        console.log("UNLOCKED PAGE")
        lockRef.current.promise = null;
        lockRef.current.resolver!();
    }, [pageIsFetching, lockRef])

    const waitForPageFetch = useCallback(async () => {
        if (lockRef.current.promise != null) {
            await lockRef.current.promise;
        }
    }, [lockRef]);

    return {
        pageIsFetching,
        lockPageFetch,
        unlockPageFetch,
        waitForPageFetch
    }
}