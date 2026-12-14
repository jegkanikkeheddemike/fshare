import type { ReactElement } from "react"

export type PopoverProps = {
    children: ReactElement
}

export const Popover = (props: PopoverProps) => {
    const { children } = props;
    return <div
        className="
            z-50 
            absolute 
            left-0 top-0 right-0 bottom-0 
            flex justify-center items-center 
            bg-amber-50/10 
        "
        onMouseEnter={e => { e.stopPropagation(); e.preventDefault() }}
        onClick={e => { e.stopPropagation(); e.preventDefault() }}

    >
        <div className="w-10/12 max-w-96 bg-amber-50 shadow-md shadow-amber-900 rounded-md">
            {children}
        </div>

    </div>
}