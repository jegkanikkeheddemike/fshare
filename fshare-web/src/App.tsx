import { BrowserRouter, Navigate, Route, Routes } from "react-router";
import { BrowsePage } from "./pages/browse/Browse.tsx";
import { AuthCallback } from "./pages/AuthCallback.tsx";
import { Header } from "./components/Header.tsx";

function App() {
  return (
    <>
      <BrowserRouter>
        <Header />
        <Routes>
          <Route path="/auth_callback" element={<AuthCallback />} />
          <Route path="/browse/*" element={<BrowsePage />} />
          <Route path="/" element={<Navigate to="/browse/" />} />
        </Routes>
      </BrowserRouter>
    </>
  )
}

export default App
