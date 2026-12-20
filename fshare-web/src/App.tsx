import { BrowserRouter, Navigate, Route, Routes } from "react-router";
import { BrowsePage } from "./pages/browse/Browse.tsx";
import { AuthCallback } from "./pages/AuthCallback.tsx";
import { Header } from "./components/Header.tsx";
import { useAuth } from "react-oidc-context";
import { useEffect, useRef } from "react";

function App() {
  const auth = useAuth();
  const recoveryAttempted = useRef(false);

  useEffect(() => {
    if (auth.isLoading || recoveryAttempted.current) {
      return;
    }

    recoveryAttempted.current = true;

    if (auth.user?.expired && auth.user.refresh_token) {
      auth.signinSilent();
    }
  }, [auth]);


  return <>
    <BrowserRouter>
      <Routes>
        <Route path="/auth_callback" element={<AuthCallback />} />
        <Route path="/browse/*" element={<>
          <Header />
          <BrowsePage />
        </>
        } />
        <Route path="/" element={<Navigate to="/browse/" />} />
      </Routes>
    </BrowserRouter>
  </>

}

export default App
