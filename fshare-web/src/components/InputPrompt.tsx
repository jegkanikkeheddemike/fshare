
import { type ReactNode } from "react";

import {
    Dialog,
    DialogSurface,
    DialogBody,
    DialogTitle,
    DialogContent,
    DialogActions,
    Button,
} from "@fluentui/react-components";

type InputPromptProps = {
    title: string,
    children: ReactNode | ReactNode[],
    onConfirm: () => void;
    onCancel: () => void;
};

export function InputPrompt({
    title,
    children,
    onConfirm,
    onCancel,
}: InputPromptProps) {

    return (
        <Dialog
            open={true}
            onOpenChange={(_, data) => {
                if (!data.open) {
                    onCancel();
                }
            }}
        >
            <DialogSurface>
                <DialogBody className="bg-amber-50 shadow-sm shadow-amber-900 rounded-md p-3">
                    <DialogTitle><span className="text-lg">{title}</span></DialogTitle>

                    <DialogContent>
                        {children}
                    </DialogContent>

                    <DialogActions>
                        <Button
                            className="hover:bg-amber-100"
                            appearance="secondary"
                            onClick={onCancel}
                        >
                            <span className="hover:bg-amber-100 px-3 py-2 rounded-md outline-sm outline-amber-900">
                                CANCEL
                            </span>
                        </Button>

                        <Button

                            appearance="primary"
                            onClick={onConfirm}
                        >
                            <span className="hover:bg-amber-100 px-3 py-2 rounded-md outline-sm outline-amber-900">
                                OK
                            </span>
                        </Button>
                    </DialogActions>
                </DialogBody>
            </DialogSurface>
        </Dialog>
    );
}
