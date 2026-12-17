import {
    createDarkTheme,
    type BrandVariants,
    type Theme,
} from "@fluentui/react-components";

// Amber/yellow brand palette
const brand: BrandVariants = {
    10: "#1F1600",
    20: "#332400",
    30: "#4D3500",
    40: "#664700",
    50: "#805900",
    60: "#996B00",
    70: "#B37D00",
    80: "#CC8F00",
    90: "#E6A100",
    100: "#FACC15",
    110: "#FBD333",
    120: "#FCDA52",
    130: "#FDE170",
    140: "#FDE98F",
    150: "#FEF0AD",
    160: "#FFF8D6",
};

export const fsAppTheme: Theme = {
    ...createDarkTheme(brand),

    // Main application background
    colorNeutralBackground1: "#1F2937",
    colorNeutralBackground2: "#374151",
    colorNeutralBackground3: "#4B5563",

    // Text
    colorNeutralForeground1: "#F9FAFB",
    colorNeutralForeground2: "#D1D5DB",
    colorNeutralForeground3: "#9CA3AF",

    // Borders
    colorNeutralStroke1: "#4B5563",
    colorNeutralStroke2: "#374151",

    // Brand / header
    colorBrandBackground: "#FACC15",
    colorBrandBackgroundHover: "#EAB308",
    colorBrandBackgroundPressed: "#CA8A04",
    colorNeutralForegroundOnBrand: "#1F2937",

    // Focus and selection
    colorStrokeFocus2: "#F59E0B",
    colorCompoundBrandStroke: "#F59E0B",
    colorCompoundBrandStrokeHover: "#D97706",
};

// Application-specific colors
export const appColors = {
    background: "#1F2937",

    header: "#FACC15",

    file: "#FFFBEB",
    fileHover: "#FEF3C7",
    fileHighlight: "#F59E0B",

    search: "#FFFBEB",
    searchOutline: "#F59E0B",
} as const;
