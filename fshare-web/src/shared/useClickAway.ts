import { useEffect, type RefObject } from "react";

export const useClickAway = (
    ref: RefObject<HTMLElement | null>,
    onClickAway: () => void
) => {
    useEffect(() => {
        const callback = (event: MouseEvent) => {
            if (!ref.current?.contains(event.target as Node)) {
                onClickAway();
            }
        };

        document.addEventListener("click", callback);

        return () => {
            document.removeEventListener("click", callback);
        };
    }, [ref, onClickAway]);
};