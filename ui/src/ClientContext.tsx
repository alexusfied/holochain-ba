import { AdminWebsocket, type AppClient, AppWebsocket, CellType, HolochainError } from "@holochain/client";
import { createContext, FC, useEffect, useRef, useState } from "react";

export const ClientContext = createContext<ClientContextValues>({
  client: undefined,
  error: undefined,
  loading: false,
});

const ClientProvider: FC<ClientProviderProps> = ({ children }) => {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<HolochainError | undefined>();
  const holochainClient = useRef<AppClient>();

  const value = {
    client: holochainClient.current,
    error,
    loading,
  };

  useEffect(() => {
    const connectClient = async () => {
      setLoading(true);
      try {
        const adminPort = import.meta.env.VITE_ADMIN_PORT;
        const appPort = import.meta.env.VITE_APP_PORT;
        const appId = import.meta.env.VITE_APP_ID;

        if (adminPort && appPort && appId) {
          const adminWs = await AdminWebsocket.connect({
            url: new URL(`ws://localhost:${adminPort}`),
          });
          const { token } = await adminWs.issueAppAuthenticationToken({
            installed_app_id: appId,
          });
          const appWs = await AppWebsocket.connect({
            url: new URL(`ws://localhost:${appPort}`),
            token: token
          });

          const appInfo = await appWs.appInfo();
          const cell = appInfo.cell_info["holochain_ba"][0];
          if (cell.type !== CellType.Provisioned) {
            throw new Error("Expected a provisioned cell");
          }

          await adminWs.authorizeSigningCredentials(cell.value.cell_id);

          holochainClient.current = appWs;
        } else {
          holochainClient.current = await AppWebsocket.connect();
        }
      } catch (error) {
        setError(error as HolochainError);
        console.error("Failed to establish websocket connection:", error);
      } finally {
        setLoading(false);
      }
    };
    connectClient();
  }, []);

  return (
    <ClientContext.Provider value={value}>
      {children}
    </ClientContext.Provider>
  );
};

interface ClientContextValues {
  client: AppClient | undefined;
  error: HolochainError | undefined;
  loading: boolean;
}

interface ClientProviderProps {
  children: React.ReactNode;
}

export default ClientProvider;
