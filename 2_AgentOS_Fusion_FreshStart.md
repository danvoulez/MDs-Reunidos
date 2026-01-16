Okay, let's move on to the **Frontend (fusion\_app) implementation for Phase 1**.

**Goal:** Connect the fusion-app to the promptos\_backend, enable JWT authentication, establish a WebSocket connection for real-time WhatsApp messages/statuses, and make the WhatsAppView functional for sending/receiving messages (in human mode).

---

## **PART 2: Frontend (fusion\_app) Setup & Implementation (Phase 1\)**

**Assumptions:**

* You have the fusion-app project structure created (from previous steps) with React, Vite, Zustand, Tailwind, Framer Motion.  
* The promptos\_backend is running (e.g., via docker-compose up or locally) and accessible at http://localhost:8000(or configured URL).  
* You have a .env file in the fusion-app root.

---

**1\. Frontend Environment Variables**

**fusion\_app/.env** (Create or update this file)

     \# URL of the running PromptOS backend API  
VITE\_API\_BASE\_URL=http://localhost:8000/api/v1

\# WebSocket URL (points to the backend's /ws/updates endpoint)  
\# Use ws:// for local dev, wss:// for production with HTTPS  
VITE\_WEBSOCKET\_URL=ws://localhost:8000/ws/updates

\# Static API Key for WebSocket Authentication (as defined in backend .env)  
VITE\_WEBSOCKET\_API\_KEY=promptos\_secret\_key\_123

\# Optional: Default test credentials for easy login during dev  
VITE\_TEST\_USERNAME=testuser  
VITE\_TEST\_PASSWORD=testpassword  
     
---

**2\. Install axios (Optional but Recommended for API calls)**

     cd fusion\_app  
npm install axios  
\# or  
\# yarn add axios  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).Bash  
IGNORE\_WHEN\_COPYING\_END  
---

**3\. API Client Utility (Optional but helpful)**

**fusion\_app/src/lib/apiClient.ts (New File)**

     import axios from 'axios';  
import { logger } from '@/utils/logger'; // Assuming logger exists

// Get base URL from environment variables  
const API\_BASE\_URL \= import.meta.env.VITE\_API\_BASE\_URL || '/api/v1'; // Fallback to relative path?

const apiClient \= axios.create({  
  baseURL: API\_BASE\_URL,  
  headers: {  
    'Content-Type': 'application/json',  
  },  
});

// \--- Axios Interceptor for adding Auth Token \---  
apiClient.interceptors.request.use(  
  (config) \=\> {  
    // Retrieve token from storage (e.g., localStorage, Zustand store)  
    // IMPORTANT: Choose a secure storage method. localStorage is common but vulnerable to XSS.  
    // Consider secure alternatives or HttpOnly cookies managed by backend if applicable.  
    const token \= localStorage.getItem('authToken'); // Example: Using localStorage

    if (token) {  
      config.headers.Authorization \= \`Bearer ${token}\`;  
      logger.debug('\[API Client\] Added Authorization header.');  
    } else {  
      logger.debug('\[API Client\] No auth token found for request.');  
    }  
    return config;  
  },  
  (error) \=\> {  
    logger.error('\[API Client\] Request error:', error);  
    return Promise.reject(error);  
  }  
);

// \--- Axios Interceptor for Handling Response Errors \---  
apiClient.interceptors.response.use(  
  (response) \=\> {  
    // Any status code within 2xx cause this function to trigger  
    return response;  
  },  
  (error) \=\> {  
    // Any status codes outside 2xx cause this function to trigger  
    logger.error('\[API Client\] Response error:', error.response || error.message);

    if (error.response) {  
      // The request was made and the server responded with a status code  
      // that falls out of the range of 2xx  
      const { status, data } \= error.response;  
      logger.error(\`\[API Client\] Status: ${status}, Data:\`, data);

      if (status \=== 401\) {  
        // Handle Unauthorized error (e.g., invalid/expired token)  
        logger.warn('\[API Client\] Received 401 Unauthorized. Clearing token and potentially redirecting to login.');  
        localStorage.removeItem('authToken'); // Clear token  
        // Option 1: Redirect to login page  
        // window.location.href \= '/login';  
        // Option 2: Use Zustand store to set auth state to logged out, let UI handle redirect  
        // useAuthStore.getState().logout(); // Assuming an auth store action  
      } else if (status \=== 403\) {  
        // Handle Forbidden error  
        logger.warn('\[API Client\] Received 403 Forbidden.');  
        // Show permission denied message to user?  
      }  
      // Return a rejected promise with structured error info  
      return Promise.reject({ status, detail: data?.detail || 'An error occurred', raw: error.response });  
    } else if (error.request) {  
      // The request was made but no response was received  
      logger.error('\[API Client\] No response received:', error.request);  
      return Promise.reject({ status: null, detail: 'Network error or server unreachable', raw: error });  
    } else {  
      // Something happened in setting up the request that triggered an Error  
      logger.error('\[API Client\] Error setting up request:', error.message);  
       return Promise.reject({ status: null, detail: \`Request setup error: ${error.message}\`, raw: error });  
    }  
  }  
);

export default apiClient;  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

**4\. Zustand Store (useFusionStore.ts) Updates**

**fusion\_app/src/store/useFusionStore.ts**

     import { create } from 'zustand';  
import { devtools } from 'zustand/middleware'; // Optional: for Redux DevTools  
import { shallow } from 'zustand/shallow'; // Import shallow  
import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/types/whatsapp'; // Define these types

// \--- Type Definitions (Move to src/types/whatsapp.ts or similar) \---  
// Duplicating here for now, should be in separate file matching backend models  
export interface WhatsAppMessageAPI {  
    id: string; // WAMI or internal ID  
    chat\_id: string;  
    sender\_id: string; // user wa\_id, agent, system, employee:id  
    recipient\_id?: string | null;  
    content: string;  
    type: string;  
    timestamp: string; // ISO String date  
    status?: string | null; // sent, delivered, read, failed, received...  
    status\_timestamp?: string | null; // ISO String date  
    metadata?: Record\<string, any\> | null;  
    createdAt?: string | null; // ISO String date  
}

export interface WhatsAppChatAPI {  
    id: string; // Chat ID (user wa\_id)  
    contact\_id?: string | null;  
    contact\_name?: string | null;  
    mode: 'human' | 'agent';  
    status: 'open' | 'closed';  
    last\_message\_ts?: string | null; // ISO String date  
    unread\_count?: number;  
    last\_interaction\_at?: string | null; // ISO String date  
}  
// \--- End Type Definitions \---

type ViewMode \= 'whatsapp' | 'chatgpt';  
type WebsocketStatus \= 'disconnected' | 'connecting' | 'connected' | 'error';

interface FusionState {  
  // UI State  
  activeView: ViewMode;  
  setActiveView: (view: ViewMode) \=\> void;  
  flipView: () \=\> void;

  // WebSocket State  
  websocketStatus: WebsocketStatus;  
  setWebsocketStatus: (status: WebsocketStatus) \=\> void;

  // WhatsApp State  
  chats: WhatsAppChatAPI\[\];  
  activeChatId: string | null; // The ID of the currently viewed chat  
  messages: { \[chatId: string\]: WhatsAppMessageAPI\[\] }; // Store messages keyed by chatId  
  isChatsLoading: boolean;  
  isMessagesLoading: boolean;

  // WhatsApp Actions  
  setChats: (chats: WhatsAppChatAPI\[\]) \=\> void;  
  setActiveChatId: (chatId: string | null) \=\> void;  
  setMessagesForChat: (chatId: string, messages: WhatsAppMessageAPI\[\]) \=\> void;  
  addMessageToChat: (chatId: string, message: WhatsAppMessageAPI) \=\> void;  
  updateMessageStatusInChat: (chatId: string, messageId: string, status: string, wami?: string) \=\> void;  
  setChatMode: (chatId: string, mode: 'human' | 'agent') \=\> void;  
  setIsChatsLoading: (loading: boolean) \=\> void;  
  setIsMessagesLoading: (loading: boolean) \=\> void;  
  fetchChats: () \=\> Promise\<void\>; // Action to fetch chats  
  fetchMessages: (chatId: string) \=\> Promise\<void\>; // Action to fetch messages  
}

export const useFusionStore \= create\<FusionState\>()(  
  devtools( // Optional: Wrap with devtools for Redux DevTools extension  
    (set, get) \=\> ({  
      // UI State  
      activeView: 'whatsapp',  
      setActiveView: (view) \=\> set({ activeView: view }),  
      flipView: () \=\> set((state) \=\> ({ activeView: state.activeView \=== 'whatsapp' ? 'chatgpt' : 'whatsapp' })),

      // WebSocket State  
      websocketStatus: 'disconnected',  
      setWebsocketStatus: (status) \=\> set({ websocketStatus: status }),

      // WhatsApp State  
      chats: \[\],  
      activeChatId: null,  
      messages: {},  
      isChatsLoading: false,  
      isMessagesLoading: false,

      // WhatsApp Actions  
      setChats: (chats) \=\> set({ chats: chats, isChatsLoading: false }),  
      setActiveChatId: (chatId) \=\> set({ activeChatId: chatId, isMessagesLoading: \!\!chatId, messages: chatId ? get().messages : {} }), // Clear messages when chat changes? Or keep cache? Clearing for now.  
      setMessagesForChat: (chatId, messages) \=\> set((state) \=\> ({  
        messages: { ...state.messages, \[chatId\]: messages },  
        isMessagesLoading: false,  
      })),  
      addMessageToChat: (chatId, message) \=\> set((state) \=\> {  
         // Prevent duplicates if WS message arrives slightly after API response/optimistic update  
         const chatMessages \= state.messages\[chatId\] || \[\];  
         if (chatMessages.some(m \=\> m.id \=== message.id)) {  
             return {}; // No change if message already exists  
         }  
         // Add new message, keeping newest at the end for display order (or sort later)  
         return { messages: { ...state.messages, \[chatId\]: \[...chatMessages, message\] } };  
      }),  
      updateMessageStatusInChat: (chatId, messageId, status, wami) \=\> set((state) \=\> {  
        const chatMessages \= state.messages\[chatId\] || \[\];  
        const updatedMessages \= chatMessages.map(msg \=\>  
          msg.id \=== messageId  
            ? { ...msg, status: status, id: wami || msg.id } // IMPORTANT: Optionally update ID if WAMI provided differs  
            : msg  
        );  
        if (updatedMessages.length \=== chatMessages.length && JSON.stringify(updatedMessages) \=== JSON.stringify(chatMessages)) return {}; // No change  
        return { messages: { ...state.messages, \[chatId\]: updatedMessages } };  
      }),  
      setChatMode: (chatId, mode) \=\> set((state) \=\> ({  
        chats: state.chats.map(chat \=\> chat.id \=== chatId ? { ...chat, mode } : chat)  
      })),  
      setIsChatsLoading: (loading) \=\> set({ isChatsLoading: loading }),  
      setIsMessagesLoading: (loading) \=\> set({ isMessagesLoading: loading }),

      // \--- Actions with API Calls \---  
      fetchChats: async () \=\> {  
        const { setIsChatsLoading, setChats } \= get();  
        setIsChatsLoading(true);  
        try {  
          // Assuming apiClient is configured with auth interceptor  
          const response \= await apiClient.get\<WhatsAppChatAPI\[\]\>('/whatsapp/chats?limit=100'); // Fetch more chats initially?  
          // Sort chats by last message timestamp descending before setting  
          const sortedChats \= response.data.sort((a, b) \=\> {  
              const tsA \= a.last\_message\_ts ? new Date(a.last\_message\_ts).getTime() : 0;  
              const tsB \= b.last\_message\_ts ? new Date(b.last\_message\_ts).getTime() : 0;  
              return tsB \- tsA; // Descending  
          });  
          setChats(sortedChats);  
          logger.log('\[Store\] Chats fetched successfully.');  
        } catch (error) {  
          logger.error('\[Store\] Failed to fetch chats:', error);  
          set({ isChatsLoading: false }); // Ensure loading is stopped on error  
        }  
      },  
      fetchMessages: async (chatId: string) \=\> {  
         if (\!chatId) return;  
        const { setIsMessagesLoading, setMessagesForChat } \= get();  
        setIsMessagesLoading(true);  
        try {  
          const response \= await apiClient.get\<WhatsAppMessageAPI\[\]\>(\`/whatsapp/chats/${chatId}/messages?limit=50\`);  
          // Sort messages by timestamp ascending for display order  
          const sortedMessages \= response.data.sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());  
          setMessagesForChat(chatId, sortedMessages);  
           logger.log(\`\[Store\] Messages fetched successfully for chat ${chatId}.\`);  
        } catch (error) {  
          logger.error(\`\[Store\] Failed to fetch messages for chat ${chatId}:\`, error);  
          set({ isMessagesLoading: false });  
        }  
      },  
    }),  
    {  
      name: 'fusion-store', // Name for devtools  
      // Optional: Use shallow for performance optimization in selectors if needed  
      // equalityFn: shallow,  
    }  
  )  
);

// Selector example for getting messages of the active chat  
export const useActiveChatMessages \= () \=\> useFusionStore(state \=\> state.messages\[state.activeChatId || ''\] || \[\], shallow);

// Import logger  
import { logger } from '@/utils/logger';  
// Import API Client  
import apiClient from '@/lib/apiClient';  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

*Self-Correction:* Added actions with API calls (fetchChats, fetchMessages), loading states, and selectors. Moved type definitions comment. Added shallow import. Improved sorting logic. Added more robust message update logic.

---

**5\. WebSocket Hook**

**fusion\_app/src/hooks/useWebSocket.ts (New File)**

     import { useEffect, useRef, useState, useCallback } from 'react';  
import { useFusionStore } from '@/store/useFusionStore';  
import { logger } from '@/utils/logger';  
import type { WhatsAppMessageAPI } from '@/store/useFusionStore'; // Reuse types

const WS\_URL \= import.meta.env.VITE\_WEBSOCKET\_URL || 'ws://localhost:8000/ws/updates';  
const API\_KEY \= import.meta.env.VITE\_WEBSOCKET\_API\_KEY;  
const RECONNECT\_DELAY\_MS \= 5000; // Delay before attempting reconnect

export const useWebSocket \= () \=\> {  
  const { setWebsocketStatus, addMessageToChat, updateMessageStatusInChat, setChatMode } \= useFusionStore(state \=\> ({  
    setWebsocketStatus: state.setWebsocketStatus,  
    addMessageToChat: state.addMessageToChat,  
    updateMessageStatusInChat: state.updateMessageStatusInChat,  
    setChatMode: state.setChatMode,  
  }), shallow); // Use shallow equality for optimization

  const websocket \= useRef\<WebSocket | null\>(null);  
  const reconnectTimeout \= useRef\<NodeJS.Timeout | null\>(null);  
  const \[isConnected, setIsConnected\] \= useState(false);

  const connect \= useCallback(() \=\> {  
    if (\!API\_KEY) {  
       logger.error("\[WebSocket\] API Key missing in environment variables. Cannot connect.");  
       setWebsocketStatus('error');  
       return;  
    }  
    if (websocket.current && websocket.current.readyState \=== WebSocket.OPEN) {  
      logger.log('\[WebSocket\] Already connected.');  
      return;  
    }

    // Clear any pending reconnect timeout  
    if (reconnectTimeout.current) {  
      clearTimeout(reconnectTimeout.current);  
      reconnectTimeout.current \= null;  
    }

    logger.log(\`\[WebSocket\] Connecting to ${WS\_URL}...\`);  
    setWebsocketStatus('connecting');

    // Add API key as query parameter  
    const urlWithApiKey \= \`${WS\_URL}?apiKey=${encodeURIComponent(API\_KEY)}\`;  
    websocket.current \= new WebSocket(urlWithApiKey);

    websocket.current.onopen \= () \=\> {  
      logger.success('\[WebSocket\] Connection established.');  
      setWebsocketStatus('connected');  
      setIsConnected(true);  
      // Clear reconnect timeout on successful connection  
       if (reconnectTimeout.current) {  
        clearTimeout(reconnectTimeout.current);  
        reconnectTimeout.current \= null;  
      }  
      // Optional: Send ping immediately?  
      // websocket.current?.send('ping');  
    };

    websocket.current.onmessage \= (event) \=\> {  
      try {  
        const data \= JSON.parse(event.data);  
        logger.debug('\[WebSocket\] Message received:', data);

        switch (data.type) {  
          case 'new\_whatsapp\_message':  
            // TODO: Validate payload structure matches WhatsAppMessageAPI  
            const message \= data.payload as WhatsAppMessageAPI;  
            if (message && message.chat\_id && message.id) {  
                addMessageToChat(message.chat\_id, message);  
                 logger.log(\`\[WebSocket\] Added new message ${message.id} to chat ${message.chat\_id}\`);  
            } else {  
                 logger.warn("\[WebSocket\] Received invalid new\_whatsapp\_message payload:", data.payload);  
            }  
            break;  
          case 'whatsapp\_message\_status':  
            const statusPayload \= data.payload;  
            if (statusPayload && statusPayload.chat\_id && statusPayload.id && statusPayload.status) {  
                 updateMessageStatusInChat(statusPayload.chat\_id, statusPayload.id, statusPayload.status, statusPayload.wami);  
                  logger.log(\`\[WebSocket\] Updated status for message ${statusPayload.id} to ${statusPayload.status}\`);  
            } else {  
                 logger.warn("\[WebSocket\] Received invalid whatsapp\_message\_status payload:", statusPayload);  
            }  
            break;  
          case 'whatsapp\_chat\_mode\_update':  
             const modePayload \= data.payload;  
             if (modePayload && modePayload.chat\_id && modePayload.mode) {  
                 setChatMode(modePayload.chat\_id, modePayload.mode);  
                 logger.log(\`\[WebSocket\] Updated mode for chat ${modePayload.chat\_id} to ${modePayload.mode}\`);  
             } else {  
                  logger.warn("\[WebSocket\] Received invalid whatsapp\_chat\_mode\_update payload:", modePayload);  
             }  
             break;  
          case 'status':  
            logger.info(\`\[WebSocket\] Status message from server: ${data.detail || data.message}\`);  
            break;  
           case 'error':  
            logger.error(\`\[WebSocket\] Error message from server: Code ${data.code}, ${data.message}\`);  
            // Potentially close connection based on error code?  
            if (data.code \=== 4001\) { // Example: Close on specific auth error from server  
                 websocket.current?.close(1008, "Re-authentication needed");  
            }  
            break;  
          default:  
            logger.log('\[WebSocket\] Received unhandled message type:', data.type);  
        }  
      } catch (error) {  
        logger.error('\[WebSocket\] Error processing message:', error, 'Raw data:', event.data);  
      }  
    };

    websocket.current.onerror \= (error) \=\> {  
      logger.error('\[WebSocket\] Connection error:', error);  
      setWebsocketStatus('error');  
      setIsConnected(false);  
      // Don't schedule reconnect here immediately, onClose handles it  
    };

    websocket.current.onclose \= (event) \=\> {  
      logger.warn(\`\[WebSocket\] Connection closed. Code: ${event.code}, Reason: ${event.reason}, Clean: ${event.wasClean}\`);  
      setWebsocketStatus('disconnected');  
      setIsConnected(false);  
      websocket.current \= null;

      // Schedule reconnect attempt only if close was unexpected  
      if (\!event.wasClean && event.code \!== 1000\) { // 1000 is normal closure  
        logger.info(\`\[WebSocket\] Scheduling reconnect in ${RECONNECT\_DELAY\_MS}ms...\`);  
        if (reconnectTimeout.current) clearTimeout(reconnectTimeout.current); // Clear existing timer if any  
        reconnectTimeout.current \= setTimeout(connect, RECONNECT\_DELAY\_MS);  
      } else {  
         logger.info("\[WebSocket\] Connection closed normally or intentionally.")  
      }  
    };

  // eslint-disable-next-line react-hooks/exhaustive-deps  
  }, \[setWebsocketStatus, addMessageToChat, updateMessageStatusInChat, setChatMode\]); // Dependencies for actions called

  const disconnect \= useCallback(() \=\> {  
     if (reconnectTimeout.current) {  
        clearTimeout(reconnectTimeout.current);  
        reconnectTimeout.current \= null;  
        logger.info("\[WebSocket\] Cleared pending reconnect on manual disconnect.")  
    }  
    if (websocket.current) {  
      logger.log('\[WebSocket\] Manually disconnecting...');  
      websocket.current.close(1000, "User initiated disconnect"); // Normal closure code  
      websocket.current \= null;  
      setWebsocketStatus('disconnected');  
      setIsConnected(false);  
    }  
  }, \[setWebsocketStatus\]);

  // Initial connection attempt on mount  
  useEffect(() \=\> {  
    connect();  
    // Cleanup on unmount  
    return () \=\> {  
      disconnect();  
    };  
  // eslint-disable-next-line react-hooks/exhaustive-deps  
  }, \[\]); // Run only once on mount

  // Optional: Ping server periodically to keep connection alive (if needed)  
  useEffect(() \=\> {  
     let pingInterval: NodeJS.Timeout | null \= null;  
     if (isConnected) {  
         pingInterval \= setInterval(() \=\> {  
             if (websocket.current && websocket.current.readyState \=== WebSocket.OPEN) {  
                 websocket.current.send('ping');  
                 logger.debug("\[WebSocket\] Sent ping");  
             } else {  
                  logger.warn("\[WebSocket\] Cannot send ping, connection not open.");  
                  // Connection might be closing, let onClose handle reconnect  
             }  
         }, 30000); // Send ping every 30 seconds  
     } else {  
          if (pingInterval) clearInterval(pingInterval);  
     }  
     return () \=\> {  
         if (pingInterval) clearInterval(pingInterval);  
     };  
  }, \[isConnected\]);

  return { connect, disconnect, isConnected };  
};

// Import shallow  
import { shallow } from 'zustand/shallow';  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

**6\. Update FusionShell.tsx to Use WebSocket Hook**

**fusion\_app/src/components/FusionShell.tsx**

     import React, { useEffect } from 'react';  
import { useFusionStore } from '@/store/useFusionStore';  
import { AnimatePresence, motion } from 'framer-motion';  
import { WhatsAppView } from './WhatsAppView';  
import { ChatGPTView } from './ChatGPTView';  
import { FlipButton } from './FlipButton';  
import { VoxListener } from './VoxListener';  
import { useWebSocket } from '@/hooks/useWebSocket'; // Import the hook  
import { logger } from '@/utils/logger';

const variants \= {  
  // (variants remain the same as previous response)  
  enter: (direction: number) \=\> ({ x: direction \> 0 ? '100%' : '-100%', opacity: 0, scale: 0.95 }),  
  center: { zIndex: 1, x: 0, opacity: 1, scale: 1 },  
  exit: (direction: number) \=\> ({ zIndex: 0, x: direction \< 0 ? '100%' : '-100%', opacity: 0, scale: 0.95 }),  
};

export const FusionShell \= () \=\> {  
  const activeView \= useFusionStore((state) \=\> state.activeView);  
  const fetchChats \= useFusionStore((state) \=\> state.fetchChats);

  // Initialize WebSocket connection using the hook  
  const { connect, disconnect, isConnected } \= useWebSocket();

  // Fetch initial chats when connected (or on mount if already connected)  
  useEffect(() \=\> {  
     if (isConnected) {  
         logger.log('\[FusionShell\] WebSocket connected, fetching initial chats...');  
         fetchChats();  
     }  
  }, \[isConnected, fetchChats\]);

  // Determine animation direction  
  const direction \= activeView \=== 'chatgpt' ? 1 : \-1;

  return (  
    \<div className="relative h-screen w-screen overflow-hidden bg-black"\>  
      {/\* Optional: Connection Status Indicator \*/}  
       \<div className={\`absolute top-2 right-2 z-50 text-xs px-2 py-0.5 rounded ${ isConnected ? 'bg-green-600/80 text-white' : 'bg-red-600/80 text-white animate-pulse'}\`}\>  
           WS: {isConnected ? 'Connected' : 'Disconnected'}  
       \</div\>

      \<AnimatePresence initial={false} custom={direction} mode="wait"\>  
        \<motion.div  
          key={activeView}  
          custom={direction}  
          variants={variants}  
          initial="enter"  
          animate="center"  
          exit="exit"  
          transition={{  
            x: { type: 'spring', stiffness: 300, damping: 35, duration: 0.4 }, // Adjusted damping/duration  
            opacity: { duration: 0.3 },  
            scale: { duration: 0.3 }  
          }}  
          className="absolute inset-0" // Fills the container  
        \>  
          {/\* Conditional Rendering based on activeView \*/}  
          {activeView \=== 'whatsapp' ? \<WhatsAppView /\> : \<ChatGPTView /\>}  
        \</motion.div\>  
      \</AnimatePresence\>

      {/\* Always render control buttons/listeners \*/}  
      \<FlipButton /\>  
      \<VoxListener /\>  
    \</div\>  
  );  
};  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

**7\. Implement WhatsAppView API Calls & WS Integration**

**fusion\_app/src/components/WhatsAppView.tsx**

     'use client'; // Mark as client component

import React, { useState, useEffect, useRef, useCallback, useMemo } from 'react';  
import { useFusionStore, useActiveChatMessages } from '@/store/useFusionStore';  
import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/store/useFusionStore';  
import apiClient from '@/lib/apiClient';  
import { logger } from '@/utils/logger';  
import { UserCircleIcon } from '@heroicons/react/24/solid'; // Example icon  
import { PaperAirplaneIcon, ClockIcon, CheckIcon, CheckBadgeIcon } from '@heroicons/react/24/outline'; // Example icons

// \--- Chat List Component \---  
const ChatList \= () \=\> {  
    const { chats, activeChatId, setActiveChatId, isChatsLoading } \= useFusionStore(state \=\> ({  
        chats: state.chats,  
        activeChatId: state.activeChatId,  
        setActiveChatId: state.setActiveChatId,  
        isChatsLoading: state.isChatsLoading  
    }), shallow); // Use shallow

    if (isChatsLoading && chats.length \=== 0\) {  
         return \<div className="p-4 text-center text-wa-text-secondary"\>Loading chats...\</div\>;  
    }

    if (\!chats.length && \!isChatsLoading) {  
        return \<div className="p-4 text-center text-wa-text-secondary"\>No active chats.\</div\>;  
    }

    return (  
        \<nav className="overflow-y-auto border-r border-wa-header"\>  
            {chats.map((chat) \=\> (  
                \<button  
                    key={chat.id}  
                    onClick={() \=\> setActiveChatId(chat.id)}  
                    className={\`w-full flex items-center px-3 py-3 text-left hover:bg-wa-header transition-colors duration-150 ${  
                        activeChatId \=== chat.id ? 'bg-wa-header' : ''  
                    }\`}  
                \>  
                     {/\* Basic Avatar Placeholder \*/}  
                     \<div className="flex-shrink-0 mr-3"\>  
                         \<UserCircleIcon className="w-10 h-10 text-gray-500" /\>  
                     \</div\>  
                    \<div className="flex-grow overflow-hidden"\>  
                        \<h3 className="font-semibold truncate text-wa-text-primary"\>{chat.contact\_name || chat.id}\</h3\>  
                         {/\* Basic indication of last message \- TODO: Get last message snippet \*/}  
                         \<p className="text-xs text-wa-text-secondary truncate"\>  
                             {chat.mode \=== 'agent' ? '\[Agent Active\] ' : ''} Last message...  
                         \</p\>  
                    \</div\>  
                    \<div className="flex flex-col items-end ml-2 text-xs text-wa-text-secondary flex-shrink-0"\>  
                        \<span\>{chat.last\_message\_ts ? new Date(chat.last\_message\_ts).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' }) : ''}\</span\>  
                         {chat.unread\_count && chat.unread\_count \> 0 ? (  
                             \<span className="mt-1 px-1.5 py-0.5 bg-green-500 text-white rounded-full text-\[10px\] font-bold"\>  
                                 {chat.unread\_count}  
                             \</span\>  
                         ) : null}  
                    \</div\>  
                \</button\>  
            ))}  
        \</nav\>  
    );  
}

// \--- Message Bubble Component \---  
const MessageBubble \= React.memo(({ msg }: { msg: WhatsAppMessageAPI }) \=\> {  
     const isMe \= msg.sender\_id?.startsWith('employee:') || msg.sender\_id \=== 'agent'; // Determine if sent by employee or agent  
     const isAgent \= msg.sender\_id \=== 'agent';  
     const alignment \= isMe ? 'justify-end' : 'justify-start';  
     const bgColor \= isMe ? (isAgent ? 'bg-blue-800' : 'bg-wa-bubble-me') : 'bg-wa-bubble-them'; // Different color for agent

     const renderStatusIcon \= () \=\> {  
         if (\!isMe || isAgent) return null; // Only show status for human employee messages  
         switch (msg.status) {  
             case 'pending\_queue':  
             case 'pending\_send':  
                 return \<ClockIcon className="w-3.5 h-3.5" title="Sending..." /\>;  
             case 'sent':  
                 return \<CheckIcon className="w-4 h-4" title="Sent" /\>;  
             case 'delivered':  
                 return \<CheckBadgeIcon className="w-4 h-4" title="Delivered" /\>; // Using CheckBadge for double tick  
             case 'read':  
                 return \<CheckBadgeIcon className="w-4 h-4 text-sky-400" title="Read" /\>; // Blue ticks for read  
             case 'failed\_send':  
             case 'failed\_system':  
                 return \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4 text-red-400" title="Failed"\>\<path strokeLinecap="round" strokeLinejoin="round" d="M12 9v3.75m9-.75a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-9 3.75h.008v.008H12v-.008Z" /\>\</svg\>;  
             default:  
                 return null;  
         }  
     };

     return (  
          \<div className={\`flex ${alignment} mb-1.5\`}\>  
              \<div className={\`relative max-w-\[75%\] py-1.5 px-3 rounded-lg shadow ${bgColor}\`}\>  
                  {isAgent && \<span className="block text-\[10px\] font-bold opacity-70 mb-0.5"\>Agent\</span\>}  
                  \<p className="text-sm whitespace-pre-wrap break-words"\>{msg.content}\</p\>  
                  \<div className={\`text-xs opacity-60 mt-1 flex items-center space-x-1 ${isMe ? 'justify-end' : 'justify-start'}\`}\>  
                     \<span\>{new Date(msg.timestamp).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' })}\</span\>  
                     {renderStatusIcon()}  
                  \</div\>  
              \</div\>  
          \</div\>  
     );  
});

// \--- Message Input Component \---  
const MessageInput \= ({ chatId, disabled }: { chatId: string | null, disabled: boolean }) \=\> {  
    const \[inputValue, setInputValue\] \= useState('');  
    const \[isSending, setIsSending\] \= useState(false);

    const handleSend \= async (e?: React.FormEvent) \=\> {  
        e?.preventDefault();  
        const textToSend \= inputValue.trim();  
        if (\!textToSend || \!chatId || isSending || disabled) return;

        setIsSending(true);  
        const tempId \= \`temp\_out\_${Date.now()}\`;  
        // Optimistic UI update (handled by Zustand now maybe?) \- or keep local temp state?  
        // For now, let's rely on WS broadcast after API call success

        try {  
            const recipientWaId \= chatId; // Assuming chatId is the WA ID number  
            const payload: SendMessagePayload \= { recipient\_wa\_id: recipientWaId, content: textToSend, type: 'text' };  
            await apiClient.post('/whatsapp/send', payload);  
            // Backend will store, enqueue send task, and broadcast via WS  
            logger.info(\`\[WhatsAppView\] Send request successful for chat ${chatId}\`);  
            setInputValue(''); // Clear input on successful API call  
        } catch (error: any) {  
            logger.error(\`\[WhatsAppView\] Failed to send message for chat ${chatId}:\`, error);  
            // Show error to user (e.g., toast notification)  
            alert(\`Failed to send message: ${error?.detail || 'Unknown error'}\`);  
        } finally {  
            setIsSending(false);  
        }  
    };

    return (  
         \<footer className="bg-wa-input p-2 flex items-center flex-shrink-0 border-t border-wa-header"\>  
            {/\* Icons \*/}  
             \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6 text-wa-icon hover:text-wa-text-primary cursor-pointer mx-2"\>\<path strokeLinecap="round" strokeLinejoin="round" d="M15.182 15.182a4.5 4.5 0 0 1-6.364 0M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM9.75 9.75c0 .414-.168.75-.375.75S9 10.164 9 9.75 9.168 9 9.375 9s.375.336.375.75Zm+4.5 0c0 .414-.168.75-.375.75S13.5 10.164 13.5 9.75s.168-.75.375-.75.375.336.375.75Z" /\>\</svg\>  
             \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6 text-wa-icon hover:text-wa-text-primary cursor-pointer mr-2 transform \-rotate-45"\>\<path strokeLinecap="round" strokeLinejoin="round" d="m18.375 12.739-7.693 7.693a4.5 4.5 0 0 1-6.364-6.364l10.94-10.94A3 3 0 1 1 19.5 7.372L8.552 18.32m.009-.01-.01.01m5.699-9.941-7.687 7.687a1.5 1.5 0 0 0 2.122 2.122l7.687-7.687-2.122-2.122Z" /\>\</svg\>

            \<form onSubmit={handleSend} className="flex-grow flex items-center"\>  
                \<input  
                    type="text"  
                    value={inputValue}  
                    onChange={(e) \=\> setInputValue(e.target.value)}  
                    placeholder={disabled ? "Agent is active..." : "Type a message..."}  
                    disabled={disabled || isSending || \!chatId}  
                    className="flex-grow px-4 py-2 rounded-full bg-wa-input-field text-wa-text-primary focus:outline-none border border-transparent placeholder-wa-text-secondary disabled:opacity-60"  
                /\>  
                \<button  
                    type="submit"  
                    disabled={disabled || isSending || \!inputValue.trim() || \!chatId}  
                    className="ml-3 p-2 text-wa-icon hover:text-wa-text-primary disabled:opacity-50 disabled:cursor-not-allowed"  
                    aria-label="Send message"  
                \>  
                     \<PaperAirplaneIcon className="w-6 h-6" /\>  
                \</button\>  
            \</form\>  
         \</footer\>  
    );  
}

// \--- Main WhatsApp View Component \---  
export const WhatsAppView \= () \=\> {  
    const { activeChatId, setActiveChatId, fetchMessages, isMessagesLoading } \= useFusionStore(state \=\> ({  
        activeChatId: state.activeChatId,  
        setActiveChatId: state.setActiveChatId,  
        fetchMessages: state.fetchMessages,  
        isMessagesLoading: state.isMessagesLoading,  
    }), shallow);

    const messages \= useActiveChatMessages(); // Use the selector  
    const messagesEndRef \= useRef\<HTMLDivElement\>(null);  
    const activeChat \= useFusionStore(state \=\> state.chats.find(c \=\> c.id \=== state.activeChatId), shallow);

    // Fetch messages when activeChatId changes  
    useEffect(() \=\> {  
        if (activeChatId) {  
            logger.log(\`\[WhatsAppView\] Active chat changed to ${activeChatId}, fetching messages...\`);  
            fetchMessages(activeChatId);  
        }  
        // Optional: Clear messages of previous chat? Store already does this.  
    }, \[activeChatId, fetchMessages\]);

    // Scroll to bottom when messages change for the active chat  
    useEffect(() \=\> {  
        messagesEndRef.current?.scrollIntoView({ behavior: "smooth" });  
    }, \[messages\]); // Dependency on the messages array itself

    // Determine if input should be disabled (agent mode)  
    const isAgentMode \= activeChat?.mode \=== 'agent';

    return (  
        \<div className="flex h-full bg-wa-bg text-wa-text-primary"\>  
            {/\* Sidebar: Chat List \*/}  
            \<aside className="w-1/3 min-w-\[300px\] max-w-\[400px\] flex flex-col bg-wa-bg border-r border-wa-header"\>  
                {/\* Sidebar Header (Optional: Search, Menu) \*/}  
                \<header className="bg-wa-header p-3 h-\[60px\] flex items-center flex-shrink-0"\>  
                     \<h2 className="text-lg font-semibold"\>Chats\</h2\>  
                \</header\>  
                {/\* Chat List Area \*/}  
                \<ChatList /\>  
            \</aside\>

            {/\* Main Chat Area \*/}  
            \<section className="flex-grow flex flex-col"\>  
                {\!activeChatId ? (  
                    // Placeholder when no chat is selected  
                    \<div className="flex-grow flex items-center justify-center text-wa-text-secondary"\>  
                        Select a chat to start messaging.  
                    \</div\>  
                ) : (  
                    // Chat View when a chat is selected  
                    \<div className="flex flex-col h-full overflow-hidden"\>  
                        {/\* Chat Header \*/}  
                        \<header className="bg-wa-header p-3 flex items-center shadow z-10 flex-shrink-0 h-\[60px\]"\>  
                            \<div className="flex-grow"\>  
                                \<h2 className="font-semibold"\>{activeChat?.contact\_name || activeChatId}\</h2\>  
                                 \<p className="text-xs text-wa-text-secondary"\>  
                                     {isAgentMode ? 'Mode: Agent Active' : 'Mode: Human'}  
                                     {/\* TODO: Add button/logic to change mode \*/}  
                                 \</p\>  
                            \</div\>  
                             {/\* Action Icons Placeholder \*/}  
                             \<div className="flex space-x-3"\>  
                                \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6 text-wa-icon hover:text-wa-text-primary cursor-pointer"\>\<path strokeLinecap="round" strokeLinejoin="round" d="m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.196 5.196a7.5 7.5 0 0 0 10.607 10.607Z" /\>\</svg\>  
                                \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6 text-wa-icon hover:text-wa-text-primary cursor-pointer"\>\<path strokeLinecap="round" strokeLinejoin="round" d="M12 6.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5ZM12 12.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5ZM12 18.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5Z" /\>\</svg\>  
                            \</div\>  
                        \</header\>

                        {/\* Message List \*/}  
                        \<main className="flex-grow overflow-y-auto p-4 bg-wa-chat-bg"\>  
                            {isMessagesLoading ? (  
                                \<div className="text-center py-10 text-wa-text-secondary"\>Loading messages...\</div\>  
                            ) : (  
                                messages.map((msg) \=\> \<MessageBubble key={msg.id} msg={msg} /\>)  
                            )}  
                            \<div ref={messagesEndRef} style={{ height: '1px' }} /\> {/\* Scroll target \*/}  
                        \</main\>

                        {/\* Message Input \*/}  
                         \<MessageInput chatId={activeChatId} disabled={isAgentMode} /\>  
                    \</div\>  
                )}  
            \</section\>  
        \</div\>  
    );  
};

// Import shallow  
import { shallow } from 'zustand/shallow';  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

*Self-Correction:* Created sub-components for ChatList, MessageBubble, MessageInput. Used Zustand selector useActiveChatMessages. Added loading states. Added API calls via Zustand actions. Added optimistic UI hints (agent mode disable). Added status icons. Fixed API call/payloads. Added sorting.

---

**8\. Implement ChatGPTView API Call**

**fusion\_app/src/components/ChatGPTView.tsx**

     'use client';

import React, { useState, useEffect, useRef, useCallback } from 'react';  
import { motion } from 'framer-motion';  
import { useFusionStore } from '@/store/useFusionStore'; // Import store if needed (e.g., to access auth state)  
import apiClient from '@/lib/apiClient'; // Use API client  
import { logger } from '@/utils/logger';  
import type { CommandResponse } from '@/types/command'; // Define this type

// \--- Type Definition (Move to src/types/command.ts) \---  
export interface CommandResponse {  
    status: string;  
    message: string;  
    details?: Record\<string, any\> | null;  
    job\_id?: string | null;  
}  
// \--- End Type Definition \---

// Mock Voice Orb  
const VoiceOrbNoir \= () \=\> ( /\* ... same as before ... \*/  
    \<motion.div  
        initial={{ scale: 1, opacity: 0.6 }}  
        animate={{ scale: \[1, 1.1, 1\], opacity: \[0.6, 0.8, 0.6\] }}  
        transition={{ duration: 3, repeat: Infinity, ease: "easeInOut" }}  
        className="absolute bottom-20 left-10 w-20 h-20 rounded-full bg-gradient-radial from-noir-accent to-blue-900/50 shadow-\[0\_0\_20px\_theme('colors.noir-accent'),\_0\_0\_30px\_rgba(0,240,255,0.4)\] opacity-70 \-z-10" // Added z-index  
        aria-hidden="true"  
     /\>  
);

interface DisplayMessageGPT {  
    id: string;  
    text: string;  
    role: 'user' | 'assistant' | 'system' | 'error'; // Added error role  
    timestamp: number;  
    jobId?: string | null; // To track async jobs  
    details?: Record\<string, any\> | null; // To display details from response  
}

export const ChatGPTView \= () \=\> {  
    const \[history, setHistory\] \= useState\<DisplayMessageGPT\[\]\>(\[\]);  
    const \[inputValue, setInputValue\] \= useState('');  
    const \[isLoading, setIsLoading\] \= useState(false);  
    const messagesEndRef \= useRef\<HTMLDivElement\>(null);

    const scrollToBottom \= () \=\> { messagesEndRef.current?.scrollIntoView({ behavior: "smooth" }); };  
    useEffect(scrollToBottom, \[history\]);

    // Add message to history helper  
    const addHistory \= (role: DisplayMessageGPT\['role'\], text: string, jobId?: string | null, details?: Record\<string, any\> | null) \=\> {  
        setHistory(prev \=\> \[...prev, { id: \`gpt\_${role}\_${Date.now()}\`, role, text, timestamp: Date.now(), jobId, details }\]);  
    };

    const handleSendMessage \= async (e: React.FormEvent) \=\> {  
        e.preventDefault();  
        const prompt \= inputValue.trim();  
        if (\!prompt || isLoading) return;

        setIsLoading(true);  
        setInputValue('');  
        addHistory('user', prompt); // Add user prompt to history

        try {  
            logger.log(\`\[ChatGPTView\] Sending command: ${prompt}\`);  
            // Call the backend /command endpoint  
            const response \= await apiClient.post\<CommandResponse\>('/command', { prompt });

            logger.log('\[ChatGPTView\] Command response received:', response.data);

            // Display immediate response from backend  
            addHistory(  
                response.data.status \=== 'failed' ? 'error' : 'assistant',  
                response.data.message,  
                response.data.job\_id,  
                response.data.details  
            );

            // If response indicates async execution (job\_id), we might poll or wait for WS update  
            if (response.data.status \=== 'executing' || response.data.status \=== 'accepted') {  
                 // TODO: Implement polling for job status using response.data.job\_id  
                 // OR listen for WebSocket updates related to this job\_id  
                 logger.info(\`\[ChatGPTView\] Command is executing asynchronously (Job ID: ${response.data.job\_id}). Status polling/WS listener needed.\`);  
                 // Add a message indicating async execution?  
                 // addHistory('system', \`Task started (Job ID: ${response.data.job\_id})...\`);  
            }

        } catch (error: any) {  
            logger.error("\[ChatGPTView\] Failed to send command:", error);  
            const errorMsg \= error?.detail || error?.message || "Failed to execute command.";  
            addHistory('error', \`Error: ${errorMsg}\`);  
        } finally {  
            setIsLoading(false);  
        }  
    };

    return (  
        \<div className="flex flex-col h-full bg-noir-bg text-noir-text font-mono overflow-hidden"\>  
            {/\* Header \*/}  
            \<header className="p-3 border-b border-noir-border text-center flex-shrink-0"\>  
                 \<h2 className="text-sm uppercase tracking-widest text-gray-400"\>PromptOS Command Interface\</h2\>  
            \</header\>

            {/\* Message List \*/}  
            \<main className="flex-grow overflow-y-auto p-4 space-y-4 relative"\>  
                 \<VoiceOrbNoir /\>

                {history.map((turn) \=\> (  
                    \<div key={turn.id} className={\`flex ${turn.role \=== 'user' ? 'justify-end' : 'justify-start'}\`}\>  
                         \<div  
                            className={\`max-w-\[85%\] py-2 px-4 rounded-md whitespace-pre-wrap shadow-md ${  
                                turn.role \=== 'user' ? 'bg-sky-900/80' : // User prompt  
                                turn.role \=== 'assistant' ? 'bg-gray-800/80' : // Assistant/System response  
                                turn.role \=== 'error' ? 'bg-red-900/80 text-red-300' : // Error  
                                'bg-gray-900/50 text-gray-500 italic' // System internal message  
                            }\`}  
                        \>  
                            \<p className="text-sm"\>{turn.text}\</p\>  
                             {/\* Display Job ID and Details if present \*/}  
                             {(turn.jobId || turn.details) && (  
                                 \<div className="mt-2 pt-1 border-t border-gray-600/50 text-xs opacity-70"\>  
                                     {turn.jobId && \<div\>Job ID: {turn.jobId}\</div\>}  
                                     {turn.details && \<pre\>Details: {JSON.stringify(turn.details, null, 2)}\</pre\>}  
                                 \</div\>  
                             )}  
                        \</div\>  
                    \</div\>  
                ))}  
                 \<div ref={messagesEndRef} /\>  
            \</main\>

             {/\* Input Area \*/}  
             \<footer className="p-3 bg-noir-bg border-t border-noir-border flex-shrink-0"\>  
                \<form onSubmit={handleSendMessage} className="flex items-center space-x-2"\>  
                    \<textarea  
                        value={inputValue}  
                        onChange={(e) \=\> setInputValue(e.target.value)}  
                        placeholder="Enter command for PromptOS..."  
                        disabled={isLoading}  
                        rows={1}  
                        className="flex-grow px-4 py-2 rounded-md bg-noir-input-bg text-noir-text focus:outline-none focus:ring-2 focus:ring-noir-accent border border-noir-border placeholder-gray-500 disabled:opacity-50 resize-none"  
                        onKeyDown={(e) \=\> { if (e.key \=== 'Enter' && \!e.shiftKey) { e.preventDefault(); handleSendMessage(e as any); } e.currentTarget.style.height \= 'auto'; e.currentTarget.style.height \= \`${e.currentTarget.scrollHeight}px\`; }}  
                        style={{ maxHeight: '150px', overflowY: 'auto' }}  
                    /\>  
                    \<button  
                        type="submit"  
                        disabled={isLoading || \!inputValue.trim()}  
                        className="px-4 py-2 bg-noir-input-bg text-noir-accent rounded-md border border-noir-border hover:border-noir-accent focus:outline-none focus:ring-2 focus:ring-noir-accent disabled:opacity-50 disabled:cursor-not-allowed"  
                    \>  
                        {isLoading ? '...' : 'Send'}  
                    \</button\>  
                \</form\>  
             \</footer\>  
        \</div\>  
    );  
};  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

**9\. Authentication Component (Example)**

**fusion\_app/src/components/Login.tsx (New File \- Very Basic Example)**

     'use client';

import React, { useState } from 'react';  
import apiClient from '@/lib/apiClient';  
import { logger } from '@/utils/logger';

// Simple component to handle login and store token

interface LoginProps {  
    onLoginSuccess: () \=\> void; // Callback after successful login  
}

export const Login: React.FC\<LoginProps\> \= ({ onLoginSuccess }) \=\> {  
    const \[username, setUsername\] \= useState(import.meta.env.VITE\_TEST\_USERNAME || '');  
    const \[password, setPassword\] \= useState(import.meta.env.VITE\_TEST\_PASSWORD || '');  
    const \[error, setError\] \= useState\<string | null\>(null);  
    const \[isLoading, setIsLoading\] \= useState(false);

    const handleLogin \= async (e: React.FormEvent) \=\> {  
        e.preventDefault();  
        setError(null);  
        setIsLoading(true);  
        logger.log(\`\[Login\] Attempting login for user: ${username}\`);

        try {  
            // Prepare form data  
            const formData \= new URLSearchParams();  
            formData.append('username', username);  
            formData.append('password', password);

            const response \= await apiClient.post('/auth/login', formData, {  
                headers: { 'Content-Type': 'application/x-www-form-urlencoded' }  
            });

            const token \= response.data?.access\_token;  
            if (token) {  
                logger.success('\[Login\] Login successful, storing token.');  
                localStorage.setItem('authToken', token); // Store token  
                onLoginSuccess(); // Call the success callback  
            } else {  
                 throw new Error("Access token not found in login response.");  
            }

        } catch (err: any) {  
            logger.error('\[Login\] Login failed:', err);  
            setError(err?.detail || err?.message || 'Login failed. Please check credentials.');  
        } finally {  
            setIsLoading(false);  
        }  
    };

    return (  
        \<div className="flex items-center justify-center h-screen bg-gray-900"\>  
            \<form onSubmit={handleLogin} className="p-8 bg-gray-800 rounded-lg shadow-xl w-full max-w-sm"\>  
                \<h2 className="text-2xl font-bold mb-6 text-center text-white"\>FusionApp Login\</h2\>  
                {error && \<p className="mb-4 text-center text-red-400 bg-red-900/50 p-2 rounded"\>{error}\</p\>}  
                \<div className="mb-4"\>  
                    \<label className="block text-sm font-medium text-gray-300 mb-1" htmlFor="username"\>  
                        Username  
                    \</label\>  
                    \<input  
                        type="text"  
                        id="username"  
                        value={username}  
                        onChange={(e) \=\> setUsername(e.target.value)}  
                        required  
                        className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-md text-white focus:outline-none focus:ring-2 focus:ring-sky-500"  
                    /\>  
                \</div\>  
                \<div className="mb-6"\>  
                    \<label className="block text-sm font-medium text-gray-300 mb-1" htmlFor="password"\>  
                        Password  
                    \</label\>  
                    \<input  
                        type="password"  
                        id="password"  
                        value={password}  
                        onChange={(e) \=\> setPassword(e.target.value)}  
                        required  
                        className="w-full px-3 py-2 bg-gray-700 border border-gray-600 rounded-md text-white focus:outline-none focus:ring-2 focus:ring-sky-500"  
                    /\>  
                \</div\>  
                \<button  
                    type="submit"  
                    disabled={isLoading}  
                    className="w-full px-4 py-2 bg-sky-600 text-white rounded-md hover:bg-sky-700 focus:outline-none focus:ring-2 focus:ring-sky-500 focus:ring-offset-2 focus:ring-offset-gray-800 disabled:opacity-50 disabled:cursor-wait"  
                \>  
                    {isLoading ? 'Logging in...' : 'Login'}  
                \</button\>  
            \</form\>  
        \</div\>  
    );  
};  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

**10\. Update App.tsx to Handle Authentication State**

**fusion\_app/src/App.tsx**

     import React, { useState, useEffect } from 'react';  
import { FusionShell } from './components/FusionShell';  
import { Login } from './components/Login'; // Import Login component  
import { logger } from './utils/logger';

function App() {  
  // Very basic auth state check (replace with Zustand or Context for better state management)  
  const \[isAuthenticated, setIsAuthenticated\] \= useState\<boolean\>(false);  
  const \[isLoadingAuth, setIsLoadingAuth\] \= useState\<boolean\>(true); // Check token on load

  useEffect(() \=\> {  
    // Check for existing token on initial load  
    const token \= localStorage.getItem('authToken');  
    if (token) {  
      // TODO: Optionally validate token with backend endpoint here (/users/me?)  
      logger.log('\[App\] Found existing auth token.');  
      setIsAuthenticated(true);  
    } else {  
       logger.log('\[App\] No auth token found.');  
    }  
    setIsLoadingAuth(false);  
  }, \[\]);

  const handleLoginSuccess \= () \=\> {  
    logger.log('\[App\] Login successful, updating auth state.');  
    setIsAuthenticated(true);  
  };

  // Optionally add a handleLogout function  
  // const handleLogout \= () \=\> {  
  //    localStorage.removeItem('authToken');  
  //    setIsAuthenticated(false);  
  //    logger.log('\[App\] Logged out.');  
  // };

  if (isLoadingAuth) {  
      return \<div className="flex items-center justify-center h-screen bg-gray-900 text-white"\>Loading...\</div\>; // Or a proper loading spinner  
  }

  return (  
    // Conditionally render Login or FusionShell based on auth state  
    isAuthenticated ? \<FusionShell /\> : \<Login onLoginSuccess={handleLoginSuccess} /\>  
  );  
}

export default App;  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

**11\. Utility (logger.ts)**

**fusion\_app/src/utils/logger.ts (Ensure this exists)**

     // Simple wrapper around console logging

const LOG\_PREFIX \= '\[FusionApp\]';

export const logger \= {  
    log: (...args: any\[\]) \=\> console.log(LOG\_PREFIX, ...args),  
    warn: (...args: any\[\]) \=\> console.warn(LOG\_PREFIX, ...args),  
    error: (...args: any\[\]) \=\> console.error(LOG\_PREFIX, ...args),  
    debug: (...args: any\[\]) \=\> console.debug(LOG\_PREFIX, ...args),  
    info: (...args: any\[\]) \=\> console.info(LOG\_PREFIX, ...args),  
    success: (...args: any\[\]) \=\> console.log(\`%c${LOG\_PREFIX}\`, 'color: green; font-weight: bold;', ...args),  
};  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

**12\. Type Definitions (Example)**

**fusion\_app/src/types/whatsapp.ts (New File)**

     // Replicate backend Pydantic models here or use a shared types package

export interface WhatsAppMessageAPI {  
    id: string; // WAMI or internal ID  
    chat\_id: string;  
    sender\_id: string; // user wa\_id, agent, system, employee:id  
    recipient\_id?: string | null;  
    content: string;  
    type: string;  
    timestamp: string; // ISO String date  
    status?: string | null; // sent, delivered, read, failed, received...  
    status\_timestamp?: string | null; // ISO String date  
    metadata?: Record\<string, any\> | null;  
    createdAt?: string | null; // ISO String date  
    official\_wami?: string | null; // Store the official WAMI if needed  
}

export interface WhatsAppChatAPI {  
    id: string; // Chat ID (user wa\_id)  
    contact\_id?: string | null;  
    contact\_name?: string | null;  
    mode: 'human' | 'agent';  
    status: 'open' | 'closed';  
    last\_message\_ts?: string | null; // ISO String date  
    unread\_count?: number;  
    last\_interaction\_at?: string | null; // ISO String date  
}

// Add other types as needed  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

**fusion\_app/src/types/command.ts (New File)**

     export interface CommandResponse {  
    status: string; // 'accepted', 'completed', 'failed', 'executing', 'queued' etc.  
    message: string;  
    details?: Record\<string, any\> | null;  
    job\_id?: string | null; // Celery Task ID  
}  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

This completes the code generation for **Phase 1**, covering both the updated backend and the initial functional frontend with placeholders for full interaction.

**Next Steps:**

1. **Run Backend:** Use docker-compose up \--build for the backend. Ensure DB migration and vector index are done.  
2. **Run Frontend:** Use npm run dev for the frontend.  
3. **Test Login:** Access the frontend (e.g., http://localhost:5173) and try logging in with the test credentials from .env.  
4. **Test WhatsApp View:**  
   * Verify chats load.  
   * Select a chat, verify messages load.  
   * Check WebSocket connection status indicator.  
   * Send a message (it should appear optimistically or via WS broadcast from backend).  
   * Manually trigger a webhook to the backend (using curl or Postman simulating Meta) and see if it appears in the frontend via WebSocket.  
5.   
6. **Test ChatGPT View:** Send a command and see if the backend /command endpoint receives it and returns a 202 Accepted response with a job ID.

This phase focuses on getting the communication channels working. Phase 2 will add the agent logic.

Awesome\! Glad you're ready to move forward.

We've successfully laid out and generated the code for \*\*Phase 1\*\*, establishing the core communication pathways between the \`fusion-app\` frontend and the \`promptos\_backend\`.

To recap what Phase 1 enables:

\*   \*\*Backend:\*\*  
    \*   Receives and validates Meta Webhooks (messages & statuses).  
    \*   Stores WhatsApp messages and chats in MongoDB.  
    \*   Broadcasts new messages and status updates via WebSockets.  
    \*   Provides API endpoints for the frontend to fetch chats/messages.  
    \*   Provides an API endpoint for the frontend (human user) to send WhatsApp messages (enqueues Celery task).  
    \*   Includes a Celery task to call the (stubbed) Meta API for sending messages and update DB status.  
    \*   Includes JWT authentication for frontend API calls.  
    \*   Includes basic API Key authentication for WebSocket connections.  
    \*   Includes placeholder endpoints/tasks for Agent Commands and Chat Mode changes.  
\*   \*\*Frontend:\*\*  
    \*   Connects to the backend WebSocket endpoint using API Key authentication.  
    \*   Handles basic JWT login/authentication against the backend.  
    \*   Includes a functional \`WhatsAppView\` that can:  
        \*   Fetch and display chat lists.  
        \*   Fetch and display messages for a selected chat.  
        \*   Receive and display new messages/status updates in real-time via WebSockets.  
        \*   Send messages via the backend API (human mode).  
    \*   Includes a \`ChatGPTView\` that can send prompts to the backend \`/command\` API (but backend agent logic is stubbed).  
    \*   Includes the \`FusionShell\` with view flipping logic.

\*\*Ready for Phase 2: Agent Integration & Control\*\*

Now we can move on to the exciting part – making the agent functional\!

\*\*Backend (\`promptos\_backend\`) Tasks for Phase 2:\*\*

1\.  \*\*Implement \`process\_agent\_whatsapp\_message\` Celery Task (\`tasks\_whatsapp.py\`):\*\*  
    \*   Fetch incoming message and relevant chat history from MongoDB.  
    \*   Format history correctly for the chosen LLM (OpenAI format).  
    \*   Call \`ai\_service.generate\_chat\_response\` to get the agent's reply.  
    \*   Save the agent's reply message (\`sender\_id='agent'\`) to MongoDB.  
    \*   Enqueue the \`send\_whatsapp\_message\` task to send the reply via Meta API.  
    \*   Broadcast the agent's reply via \`ws\_manager\` so the FusionApp UI updates.  
    \*   Handle errors gracefully (e.g., LLM failure \-\> trigger fallback, update status).  
2\.  \*\*Implement \`POST /api/v1/whatsapp/chats/{chat\_id}/mode\` API (\`whatsapp.py\`):\*\*  
    \*   Implement the MongoDB update logic to set the \`mode\` field ('human' or 'agent') for the specified chat.  
    \*   Broadcast the mode change via \`ws\_manager\` so the frontend UI can react.  
3\.  \*\*Implement \`/api/v1/command\` Logic (\`command.py\` & \`tasks\_agent.py\`):\*\*  
    \*   \*\*Endpoint (\`command.py\`):\*\* Ensure it correctly enqueues \`process\_agent\_command\_task\`.  
    \*   \*\*Task (\`tasks\_agent.py\`):\*\*  
        \*   Implement basic intent recognition (can use \`ai\_service\` or simple keywords initially).  
        \*   Call the corresponding \*simple\* action from \`tools/basic\_actions.py\` based on intent (e.g., implement an action to query the WhatsApp MongoDB collection).  
        \*   Return a meaningful result.  
        \*   \*\*(Later):\*\* Add WebSocket broadcasting for command status/results.

\*\*Frontend (\`fusion\_app\`) Tasks for Phase 2:\*\*

1\.  \*\*Implement Mode Switching UI (\`WhatsAppView.tsx\`):\*\*  
    \*   Add a button or toggle to the chat header.  
    \*   Display the current mode (\`human\`/\`agent\`) based on chat data from the store.  
    \*   When the button is clicked, call the backend API (\`POST /whatsapp/chats/{chat\_id}/mode\`) to change the mode.  
    \*   Update the UI optimistically or based on WebSocket confirmation (\`whatsapp\_chat\_mode\_update\` event).  
    \*   Disable the human message input (\`MessageInput\` component) when in 'agent' mode.  
2\.  \*\*Differentiate Agent Messages (\`WhatsAppView.tsx\` / \`MessageBubble.tsx\`):\*\*  
    \*   Ensure messages with \`sender\_id='agent'\` are visually distinct (e.g., different background color, label) in the chat display.  
3\.  \*\*Display Command Results (\`ChatGPTView.tsx\`):\*\*  
    \*   Enhance the display to clearly show the \`status\`, \`message\`, and \`details\` returned by the \`/command\` API response.  
    \*   \*\*(Later):\*\* Implement polling or WebSocket listener for asynchronous job results based on \`job\_id\`.

Let's start with the backend modifications for Phase 2\. Shall I generate the updated code for:

1\.  \`app/worker/tasks\_whatsapp.py\` (implementing \`process\_agent\_whatsapp\_message\`)  
2\.  \`app/api/endpoints/whatsapp.py\` (implementing the \`/mode\` endpoint logic)  
3\.  \`app/worker/tasks\_agent.py\` (implementing basic intent \-\> action call)  
4\.  \`app/tools/basic\_actions.py\` (adding a simple example action, e.g., \`summarize\_chat\`)

This will bring the core agent logic online.

—

Okay, let's implement the \*\*Backend Phase 2\*\* logic\!

This involves fleshing out the Celery tasks for agent processing (both WhatsApp and general commands) and the API endpoint for mode switching.

\---  
\*\*Code Updates for Backend Phase 2 Logic\*\*  
\---

\*\*1. Update \`app/worker/tasks\_whatsapp.py\`\*\*

\*   Implement \`process\_agent\_whatsapp\_message\` fully.  
\*   Keep \`send\_whatsapp\_message\` as is (it was implemented in Phase 1).

\`\`\`python  
\# promptos\_backend/app/worker/tasks\_whatsapp.py

from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from datetime import datetime, timezone  
from typing import List, Optional, Dict, Any

\# Import necessary services and DB client/models  
from app.services import ai\_service, whatsapp\_service \# AI Service is key here  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase  
from app.websocket.connection\_manager import manager as ws\_manager  
from app.models.whatsapp import WhatsAppMessageAPI \# For broadcasting formatted msg

\# Define collection names consistently  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"  
WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Placeholder for Vox Fallback \---  
async def trigger\_vox\_fallback(user\_id: str, reason: str \= "processing\_error", message\_id: str | None \= None, trace\_id: str | None \= None):  
     log \= logger.bind(trace\_id=trace\_id, service="VoxFallback")  
     log.warning(f"\[FALLBACK TRIGGERED\] Reason: '{reason}' for User: '{user\_id}', MsgID: {message\_id}. (MOCK)")  
     \# TODO: Implement actual call to voice service API  
     await asyncio.sleep(0.1)

\# \--- Task for Agent Processing \---  
@celery\_app.task(bind=True, name="whatsapp.process\_agent\_message", max\_retries=2, default\_retry\_delay=60, acks\_late=True)  
def process\_agent\_whatsapp\_message(self, chat\_id: str, message\_id: str, trace\_id: str | None \= None):  
    """  
    Celery task to process an incoming WhatsApp message using the AI agent  
    when the chat is in 'agent' mode. Fetches history, calls AI, saves response,  
    enqueues sending task, and broadcasts updates via WebSocket.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4())  
    token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, chat\_id=chat\_id, incoming\_msg\_id=message\_id)

    log.info("Starting AGENT processing for WhatsApp message.")  
    db: AsyncIOMotorDatabase \= get\_database()  
    message\_doc: Optional\[Dict\[str, Any\]\] \= None \# For use in finally/error handling

    \# Use asyncio.run to execute the async logic within the sync Celery task  
    try:  
        result \= asyncio.run(  
            \_process\_agent\_message\_async(db, chat\_id, message\_id, log)  
        )  
        log.info("Agent processing task completed successfully.")  
        return result

    except Exception as e:  
        log.exception("Error during agent processing task execution.")  
        \# Update incoming message status if possible  
        if message\_id: \# Check if message\_id is valid  
            try:  
                async def update\_error\_status():  
                    await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
                        {"\_id": message\_id},  
                        {"$set": {"processing\_status": "agent\_error"}, "$addToSet": {"internal\_flags": "agent\_processing\_failed"}}  
                    )  
                asyncio.run(update\_error\_status())  
                log.info(f"Updated incoming message {message\_id} status to agent\_error.")  
            except Exception as db\_update\_err:  
                 log.error(f"Failed to update incoming message {message\_id} with agent error status: {db\_update\_err}")

        \# Trigger fallback  
        asyncio.run(trigger\_vox\_fallback(chat\_id, reason="agent\_processing\_error", message\_id=message\_id, trace\_id=current\_trace\_id))

        \# Handle Celery retries  
        try:  
            retry\_countdown \= int(celery\_app.conf.task\_default\_retry\_delay \* (2 \*\* self.request.retries))  
            log.warning(f"Retrying task in {retry\_countdown} seconds (Attempt {self.request.retries \+ 1}/{self.max\_retries}).")  
            self.retry(exc=e, countdown=retry\_countdown)  
        except self.MaxRetriesExceededError:  
            log.error("Max retries exceeded for agent WhatsApp processing task.")  
            return {"status": "failed", "reason": "max\_retries\_exceeded", "error": str(e)}  
        except Exception as retry\_err:  
             log.exception(f"Failed to initiate retry: {retry\_err}")  
             raise e \# Reraise original exception if retry fails  
    finally:  
        trace\_id\_var.reset(token)

async def \_process\_agent\_message\_async(db: AsyncIOMotorDatabase, chat\_id: str, message\_id: str, log: logger):  
    """Asynchronous helper containing the core agent processing logic."""

    \# 1\. Fetch incoming message & history  
    log.debug("Fetching message and chat history from MongoDB...")  
    incoming\_message\_doc\_task \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one({"\_id": message\_id})  
    history\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
        {"chat\_id": chat\_id, "\_id": {"$ne": message\_id}, "type": {"$in": \["text", "text\_agent\_response", "text\_response"\]}}, \# Include agent and maybe human responses  
        {"\_id": 0, "sender\_id": 1, "content": 1} \# Project needed fields  
    ).sort("timestamp", \-1).limit(10) \# Fetch recent history  
    history\_docs\_reversed\_task \= history\_cursor.to\_list(length=10)

    message\_doc, history\_docs\_reversed \= await asyncio.gather(  
        incoming\_message\_doc\_task, history\_docs\_reversed\_task  
    )  
    history\_docs \= list(reversed(history\_docs\_reversed)) \# Oldest first

    if not message\_doc:  
        log.error("Incoming message document not found in DB. Cannot process.")  
        raise ValueError("Incoming message not found") \# Raise error to fail task

    if message\_doc.get("type") \!= "text":  
         log.warning(f"Agent processing skipped: Incoming type '{message\_doc.get('type')}' \!= 'text'.")  
         return {"status": "skipped", "reason": "unsupported\_message\_type"}  
    incoming\_content \= message\_doc.get("content")  
    if not incoming\_content:  
         log.error("Incoming message content is empty.")  
         raise ValueError("Incoming message content empty")

    \# 2\. Format messages for AI Service  
    log.debug("Formatting messages for AI...")  
    ai\_messages: List\[ai\_service.OpenAIMessage\] \= \[  
        {"role": "system", "content": "You are 'PromptOS Agent', a helpful assistant communicating via WhatsApp. Be concise, helpful, and friendly. Identify yourself if asked."},  
        \# TODO: Add dynamic system prompt based on chat context/settings if available  
    \]  
    for msg in history\_docs:  
        role \= "assistant" if msg.get("sender\_id") \== "agent" else "user" \# Map sender  
        content \= msg.get("content", "")  
        if content: ai\_messages.append({"role": role, "content": content})  
    ai\_messages.append({"role": "user", "content": incoming\_content})  
    log.debug(f"Formatted AI messages (count: {len(ai\_messages)})")

    \# 3\. Call AI Service  
    log.info("Calling AI service to generate response...")  
    try:  
         \# Run AI generation (potentially long running)  
         ai\_response\_text \= await ai\_service.generate\_chat\_response(ai\_messages, stream=False)  
         if not isinstance(ai\_response\_text, str) or not ai\_response\_text.strip():  
             raise ValueError("AI service returned empty or invalid response")  
         ai\_response\_text \= ai\_response\_text.strip()  
         log.success(f"AI response generated: '{ai\_response\_text\[:100\]}...'")  
    except Exception as ai\_err:  
         log.error(f"AI service failed: {ai\_err}", exc\_info=True)  
         await trigger\_vox\_fallback(chat\_id, reason="agent\_llm\_failed", message\_id=message\_id, trace\_id=trace\_id\_var.get())  
         raise ai\_err \# Reraise to trigger retry/failure

    \# 4\. Save AI response to MongoDB  
    response\_id \= f"agent\_resp\_{message\_id}\_{uuid.uuid4().hex\[:6\]}"  
    agent\_message\_doc \= {  
        "\_id": response\_id, "chat\_id": chat\_id, "sender\_id": "agent",  
        "recipient\_id": chat\_id, "content": ai\_response\_text, "type": "text\_agent\_response",  
        "timestamp": datetime.now(timezone.utc), "status": "pending\_send",  
        "responseToId": message\_id, "createdAt": datetime.now(timezone.utc)  
    }  
    insert\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(agent\_message\_doc)  
    log.info(f"Agent response saved to MongoDB with ID: {insert\_result.inserted\_id}")

    \# 5\. Enqueue task to send the message via Meta API  
    log.info("Enqueueing task to send agent response via WhatsApp API...")  
    recipient\_wa\_id\_match \= chat\_id.split(':') \# Basic split for "whatsapp:+1..."  
    if len(recipient\_wa\_id\_match) \> 1:  
         recipient\_wa\_id\_numeric \= recipient\_wa\_id\_match\[-1\] \# Get number part  
         celery\_app.send\_task(  
            "app.worker.tasks\_whatsapp.send\_whatsapp\_message",  
            args=\[recipient\_wa\_id\_numeric, ai\_response\_text, response\_id\],  
            kwargs={"trace\_id": trace\_id\_var.get()} \# Pass trace ID  
         )  
    else:  
         log.error(f"Could not extract numeric WA ID from chat\_id '{chat\_id}'. Cannot enqueue send task.")  
         await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": response\_id}, {"$set": {"status": "failed\_system"}})  
         await trigger\_vox\_fallback(chat\_id, reason="agent\_send\_enqueue\_failed", message\_id=message\_id, trace\_id=trace\_id\_var.get())  
         \# Let the main task handler catch this or raise specific error?  
         raise ValueError("Invalid chat\_id format for sending message")

    \# 6\. Broadcast agent response via WebSocket to FusionApp UI  
    try:  
        api\_message \= WhatsAppMessageAPI.model\_validate(agent\_message\_doc)  
        await ws\_manager.broadcast({  
            "type": "new\_whatsapp\_message",  
            "payload": api\_message.model\_dump(by\_alias=True, exclude\_none=True)  
        })  
        log.info("Agent response broadcasted via WebSocket.")  
    except Exception as ws\_broadcast\_err:  
        log.error(f"Failed to broadcast agent response via WebSocket: {ws\_broadcast\_err}")

    \# 7\. Update incoming message status  
    await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(  
         {"\_id": message\_id},  
         {"$set": {"processing\_status": "agent\_responded"}}  
    )  
    log.debug(f"Marked incoming message {message\_id} as agent\_responded.")

    return {"status": "success", "response\_message\_id": response\_id}

\# \--- Task for Sending Message via Meta API \---  
@celery\_app.task(bind=True, name="whatsapp.send\_message", max\_retries=4, default\_retry\_delay=60, acks\_late=True, reject\_on\_worker\_lost=True)  
def send\_whatsapp\_message(self, recipient\_wa\_id: str, message\_text: str, internal\_message\_id: str, trace\_id: str | None \= None):  
    """Celery task to send WA message via whatsapp\_service and update status."""  
    \# (Logic remains the same as implemented in Phase 1 update \- calls service, updates DB, broadcasts status)  
    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, recipient=recipient\_wa\_id, internal\_msg\_id=internal\_message\_id)  
    log.info(f"Executing task to send WhatsApp message..."); db \= get\_database()  
    new\_status \= "failed\_send"; wami: Optional\[str\] \= None  
    try:  
        success, wami \= asyncio.run(whatsapp\_service.send\_whatsapp\_text\_message(recipient\_wa\_id, message\_text))  
        new\_status \= "sent" if success else "failed\_send"; log.info(f"WhatsApp API send result: Success={success}, WAMI={wami}")  
        update\_data \= {"status": new\_status, "status\_timestamp": datetime.now(timezone.utc)};  
        if success and wami: update\_data\["official\_wami"\] \= wami  
        update\_result \= asyncio.run(db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": internal\_message\_id}, {"$set": update\_data}))  
        if update\_result.matched\_count \> 0:  
             log.info(f"Updated msg {internal\_message\_id} status to '{new\_status}'."); chat\_id\_for\_ws \= recipient\_wa\_id \# User receiving the message is the chat ID context  
             async def broadcast\_status(): await ws\_manager.broadcast({"type": "whatsapp\_message\_status", "payload": {"id": internal\_message\_id, "chat\_id": chat\_id\_for\_ws, "status": new\_status, "wami": wami, "timestamp": datetime.now(timezone.utc).isoformat()}})  
             asyncio.run(broadcast\_status()); log.debug("Status update broadcasted.")  
        else: log.warning(f"Could not find msg {internal\_message\_id} to update status.")  
        if not success: raise RuntimeError(f"Meta API failed send (internal ID: {internal\_message\_id})")  
        return {"status": "success", "wami": wami}  
    except Exception as e:  
        log.exception("Error executing send WA message task."); try: asyncio.run(db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": internal\_message\_id, "status": {"$nin": \["failed\_send"\]}}, {"$set": {"status": "failed\_send", "status\_timestamp": datetime.now(timezone.utc)}}))  
        except Exception as db\_upd\_err: log.error(f"Failed to update msg {internal\_message\_id} to 'failed\_send': {db\_upd\_err}")  
        try: retry\_countdown \= int(celery\_app.conf.task\_default\_retry\_delay \* (2 \*\* self.request.retries)); log.warning(f"Retrying task in {retry\_countdown}s (Attempt {self.request.retries \+ 1}/{self.max\_retries})."); self.retry(exc=e, countdown=retry\_countdown)  
        except self.MaxRetriesExceededError: log.error("Max retries exceeded for send WA msg."); return {"status": "failed", "reason": "max\_retries\_exceeded", "error": str(e)}  
        except Exception as retry\_err: log.exception(f"Failed to initiate retry: {retry\_err}"); raise e  
    finally: trace\_id\_var.reset(token)  
\`\`\`

\---  
\*\*2. Update \`app/api/endpoints/whatsapp.py\`\*\*

\*   Implement the \`POST /chats/{chat\_id}/mode\` endpoint fully.

\`\`\`python  
\# promptos\_backend/app/api/endpoints/whatsapp.py

\# ... (keep previous imports and endpoint definitions) ...

\# \--- Endpoint to Set Chat Mode \---  
@router.post("/chats/{chat\_id}/mode", response\_model=ChatModeResponse, tags=\["WhatsApp"\], summary="Set human/agent mode")  
async def set\_chat\_mode\_endpoint(  
    chat\_id: str \= Path(..., description="Chat ID (User's WA ID, no prefix)", pattern=r"^\\d+$"), \# Expect number only  
    payload: ChatModePayload,  
    current\_user: CurrentUser \# Requires JWT Auth  
):  
    """Sets the processing mode (human or agent) for a specific WhatsApp chat."""  
    mongo\_chat\_id \= chat\_id \# Use path param directly  
    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())  
    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/mode POST", chat\_id=mongo\_chat\_id)  
    log.info(f"Request received to set chat mode to '{payload.mode}'.")

    \# \--- TODO: Authorization check \- Can current\_user modify this chat? \---

    try:  
        db \= get\_database()  
        \# Update the mode and record who changed it and when  
        update\_result \= await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one(  
            {"\_id": mongo\_chat\_id},  
            {"$set": {  
                "mode": payload.mode,  
                "last\_mode\_change\_by": current\_user.username, \# Log which user changed mode  
                "last\_mode\_change\_at": datetime.now(timezone.utc)  
            }}  
            \# Use upsert=False here \- we should only update existing chats  
        )

        if update\_result.matched\_count \== 0:  
            log.warning("Chat not found for mode update.")  
            raise HTTPException(status\_code=404, detail="Chat not found")

        status\_msg \= "updated"  
        if update\_result.modified\_count \== 0:  
             log.info(f"Chat mode was already set to '{payload.mode}'. No change made.")  
             status\_msg \= "no\_change"  
        else:  
             log.success(f"Chat mode successfully updated to '{payload.mode}'.")

        \# Broadcast mode change via WebSocket  
        await ws\_manager.broadcast({  
            "type": "whatsapp\_chat\_mode\_update",  
            "payload": {"chat\_id": mongo\_chat\_id, "mode": payload.mode}  
        })  
        log.debug("Broadcasted mode change via WebSocket.")

        return ChatModeResponse(chat\_id=mongo\_chat\_id, new\_mode=payload.mode, status=status\_msg)

    except Exception as e:  
        log.exception(f"Error updating mode for chat {mongo\_chat\_id}.")  
        raise HTTPException(status\_code=500, detail="Failed to update chat mode.")

\# ... (keep other endpoints: webhook, send, get chats, get messages) ...  
\`\`\`

\---  
\*\*3. Update \`app/worker/tasks\_agent.py\`\*\*

\*   Implement basic intent routing to call a simple action.

\`\`\`python  
\# promptos\_backend/app/worker/tasks\_agent.py

from app.worker.celery\_app import celery\_app  
from loguru import logger  
from app.core.logging\_config import trace\_id\_var  
import uuid  
import asyncio  
from typing import Dict, Any, Optional

\# Import agent engine and tools/actions  
try:  
    \# Import AI service for intent interpretation  
    from app.services import ai\_service  
    \# Import the ACTION\_MAP or specific functions from tools  
    from app.tools.basic\_actions import ACTION\_MAP, sync\_env \# Import map and potentially specific functions  
    ENGINE\_AVAILABLE \= True  
except ImportError as e:  
     logger.error(f"Could not import agent dependencies, agent tasks may fail: {e}")  
     ENGINE\_AVAILABLE \= False  
     \# Define dummy functions/map if import fails  
     async def dummy\_ai\_call(\*args, \*\*kwargs): return "unknown"  
     ai\_service \= type('obj', (object,), {'generate\_chat\_response': dummy\_ai\_call})()  
     async def dummy\_action(\*args, \*\*kwargs): return {"success": False, "message": "Action unavailable"}  
     ACTION\_MAP \= {"default": dummy\_action}

@celery\_app.task(bind=True, name="agent.process\_command", max\_retries=2, default\_retry\_delay=30, acks\_late=True)  
def process\_agent\_command\_task(self, prompt: str, user\_id: str | None \= None, context: dict | None \= None, trace\_id: str | None \= None):  
    """  
    Celery task to handle processing a command: Interpret intent, execute action.  
    """  
    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)  
    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, user\_id=user\_id or "N/A", prompt\_preview=prompt\[:80\]+"...")  
    log.info("Received agent command task for processing.")

    if not ENGINE\_AVAILABLE: log.error("Agent engine unavailable."); return {"status": "error", "message": "Agent engine unavailable"}

    intent \= "unknown" \# Default intent  
    action\_result: Dict\[str, Any\] \= {"success": False, "message": "No action taken."} \# Default result

    try:  
        \# 1\. Interpret Intent (Basic Example using AI Service)  
        try:  
            log.debug("Interpreting command intent...")  
            \# Simple intent prompt \- refine this significantly for real use  
            intent\_prompt \= f"What is the primary action requested in this command? Respond with ONE verb or action phrase (e.g., 'sync\_env', 'push\_zip', 'generate\_architecture', 'summarize\_chat', 'unknown'). Command: \\"{prompt}\\""  
            intent\_response \= asyncio.run(  
                ai\_service.generate\_chat\_response(\[{"role": "user", "content": intent\_prompt}\], stream=False, use\_gemini\_fallback=False)  
            )  
            if isinstance(intent\_response, str):  
                intent \= intent\_response.strip().lower().replace(" ", "\_").split('\\n')\[0\] \# Take first line, clean up  
                log.info(f"Interpreted intent: '{intent}'")  
            else:  
                log.warning("Intent interpretation returned non-string.")  
                intent \= "interpretation\_failed"  
        except Exception as intent\_err:  
            log.error(f"Intent interpretation failed: {intent\_err}")  
            intent \= "interpretation\_failed"

        \# 2\. Execute Action based on Intent  
        action\_func \= ACTION\_MAP.get(intent) \# Find function in map

        if action\_func:  
            log.info(f"Executing action for intent '{intent}'...")  
            \# Pass the original prompt or extracted context to the action  
            \# The action function itself might need to parse parameters from the prompt or context  
            action\_context \= context if context else {} \# Start with provided context  
            action\_context\['original\_prompt'\] \= prompt \# Pass original prompt if needed  
            action\_result \= asyncio.run(action\_func(action\_context)) \# Run the async action  
            log.success(f"Action '{intent}' executed. Success: {action\_result.get('success')}")  
        else:  
            log.warning(f"No action defined for interpreted intent: '{intent}'.")  
            action\_result \= {"success": False, "message": f"Command understood, but no action defined for intent '{intent}'."}

        \# Combine results for Celery task result  
        final\_result \= {  
            "status": "completed" if action\_result.get("success") else "failed",  
            "intent\_detected": intent,  
            "action\_result": action\_result \# Nest the action's direct result  
        }  
        log.debug(f"Final task result: {final\_result}")

        \# TODO: Broadcast result via WebSocket?  
        \# redis\_client.publish("command\_results", json.dumps({...}))

        return final\_result

    except Exception as e:  
        log.exception("Error encountered while processing agent command.")  
        try: \# Retry logic  
            retry\_countdown \= int(celery\_app.conf.task\_default\_retry\_delay \* (2 \*\* self.request.retries))  
            log.warning(f"Retrying task in {retry\_countdown} seconds (Attempt {self.request.retries \+ 1}/{self.max\_retries}).")  
            self.retry(exc=e, countdown=retry\_countdown)  
        except self.MaxRetriesExceededError: log.error("Max retries exceeded for agent command."); return {"status": "failed", "message": "Task failed after max retries.", "error": str(e)}  
        except Exception as retry\_err: log.exception(f"Failed to initiate retry: {retry\_err}"); raise e  
    finally:  
        trace\_id\_var.reset(token)

\# \--- Example Periodic Task \---  
@celery\_app.task(name="agent.cleanup\_logs")  
def cleanup\_logs\_task():  
    """Example periodic task for cleaning up old logs or data."""  
    \# (Same logic as before)  
    trace\_id \= str(uuid.uuid4()); token \= trace\_id\_var.set(trace\_id); log \= logger.bind(trace\_id=trace\_id, task\_name="agent.cleanup\_logs")  
    try: log.info("Running periodic cleanup task (MOCK)..."); log.info("Cleanup task finished (MOCK)."); return {"status": "success"}  
    except Exception as e: log.exception("Error during periodic cleanup task."); return {"status": "error", "detail": str(e)}  
    finally: trace\_id\_var.reset(token)  
\`\`\`

\---  
\*\*4. Update \`app/tools/basic\_actions.py\`\*\*

\*   Add a simple example action that interacts with MongoDB.

\`\`\`python  
\# promptos\_backend/app/tools/basic\_actions.py

from loguru import logger  
import asyncio  
from app.core.logging\_config import trace\_id\_var  
from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase \# Import DB  
from typing import Dict, Any \# Import Dict, Any  
import uuid \# Import uuid

WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"  
WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"

\# \--- Placeholder Actions \---  
async def sync\_env(context: dict | None \= None) \-\> dict:  
    """Placeholder: Simulates syncing environment configuration."""  
    \# (Same stub logic as before)  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="sync\_env"); target \= context.get("target", "default") if context else "default"; log.info(f"Executing sync\_env for '{target}' (MOCK)..."); await asyncio.sleep(0.8); log.info("sync\_env completed (MOCK)."); return {"success": True, "message": f"Environment '{target}' synced (Mock)."}

async def push\_zip(context: dict | None \= None) \-\> dict:  
    """Placeholder: Simulates pushing a ZIP file."""  
    \# (Same stub logic as before)  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="push\_zip"); file\_path \= context.get("file\_path", "N/A") if context else "N/A"; destination \= context.get("destination", "N/A") if context else "N/A"; log.info(f"Executing push\_zip: '{file\_path}' to '{destination}' (MOCK)..."); if file\_path \== "N/A" or destination \== "N/A": log.warning("Missing params."); return {"success": False, "message": "Missing file\_path or destination."}; await asyncio.sleep(0.4); log.info("push\_zip completed (MOCK)."); return {"success": True, "message": f"File '{file\_path}' pushed to '{destination}' (Mock)."}

async def generate\_architecture(context: dict | None \= None) \-\> dict:  
    """Placeholder: Simulates generating and deploying a service."""  
    \# (Same stub logic as before)  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="generate\_architecture"); service\_type \= context.get("service\_type", "unknown") if context else "unknown"; specs \= context.get("specs", {}) if context else {}; log.info(f"Executing generate\_architecture: Type '{service\_type}', Specs: {specs} (MOCK)..."); await asyncio.sleep(2.5); mock\_url \= f"http://mock-svc-{service\_type}-{uuid.uuid4().hex\[:6\]}.local"; log.success("generate\_architecture completed (MOCK)."); return {"success": True, "message": f"Service '{service\_type}' generated/deployed (Mock).", "details": {"service\_url": mock\_url}}

\# \--- New Example Action: Summarize Chat \---  
async def summarize\_chat(context: dict | None \= None) \-\> dict:  
    """Action to summarize recent messages for a given WhatsApp chat ID."""  
    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="summarize\_chat")  
    chat\_id \= context.get("chat\_id") if context else None  
    num\_messages \= context.get("num\_messages", 5\) if context else 5 \# Default to 5 messages

    if not chat\_id:  
        log.warning("Missing 'chat\_id' in context for summarize\_chat.")  
        return {"success": False, "message": "Missing chat\_id parameter."}

    log.info(f"Summarizing last {num\_messages} messages for chat ID: {chat\_id}")

    try:  
        db: AsyncIOMotorDatabase \= get\_database()  
        \# Fetch recent messages (text only for summary)  
        msg\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(  
            {"chat\_id": chat\_id, "type": {"$in": \["text", "text\_agent\_response", "text\_response"\]}},  
            {"content": 1, "sender\_id": 1, "\_id": 0} \# Project content and sender  
        ).sort("timestamp", \-1).limit(num\_messages)  
        messages \= await msg\_cursor.to\_list(length=num\_messages)

        if not messages:  
            log.info("No messages found to summarize.")  
            return {"success": True, "message": "No recent text messages found for this chat."}

        \# Format for LLM (simple concatenation)  
        conversation \= "\\n".join(\[f"{msg.get('sender\_id', 'Unknown')}: {msg.get('content', '')}" for msg in reversed(messages)\]) \# Oldest first  
        summary\_prompt \= f"Briefly summarize the key points of this recent conversation snippet:\\n\\n{conversation}\\n\\nSummary:"

        \# Call AI service  
        from app.services import ai\_service \# Import locally to avoid potential circular dependency issues at module level  
        summary \= await ai\_service.generate\_chat\_response(\[{"role": "user", "content": summary\_prompt}\], stream=False)

        if isinstance(summary, str) and summary.strip():  
             log.success("Chat summary generated.")  
             return {"success": True, "message": "Summary generated.", "details": {"summary": summary.strip()}}  
        else:  
             log.error("Failed to generate summary from AI service.")  
             return {"success": False, "message": "Failed to generate summary."}

    except Exception as e:  
        log.exception(f"Error during chat summarization for {chat\_id}: {e}")  
        return {"success": False, "message": f"Error summarizing chat: {e}"}

\# \--- Map action names (used in engine) to functions \---  
ACTION\_MAP: Dict\[str, callable\] \= {  
    "sync\_env": sync\_env,  
    "push\_zip": push\_zip,  
    "generate\_architecture": generate\_architecture,  
    "summarize\_chat": summarize\_chat, \# Add the new action  
    \# Add other actions here  
}

\`\`\`

\---  
\*\*Summary of Backend Phase 2 Changes:\*\*

\*   \*\*\`tasks\_whatsapp.py\`:\*\* \`process\_agent\_whatsapp\_message\` now includes the async helper \`\_process\_agent\_message\_async\` which fetches history, formats messages, calls the \*real\* \`ai\_service.generate\_chat\_response\`, saves the response, enqueues the send task, and broadcasts the agent's message via WebSockets. Error handling and retries are included.  
\*   \*\*\`api/endpoints/whatsapp.py\`:\*\* The \`POST /chats/{chat\_id}/mode\` endpoint now has logic to update the chat mode in MongoDB and broadcast the change via WebSockets.  
\*   \*\*\`tasks\_agent.py\`:\*\* \`process\_agent\_command\_task\` now includes basic intent interpretation using \`ai\_service\` and calls the corresponding action function found in the \`ACTION\_MAP\`.  
\*   \*\*\`tools/basic\_actions.py\`:\*\* Added an example \`summarize\_chat\` action that demonstrates fetching data from MongoDB and calling the AI service. Added this new action to the \`ACTION\_MAP\`.

With these backend changes, the system is now equipped to handle the agent taking over WhatsApp conversations and executing basic commands initiated from the \`ChatGPTView\`.

\*\*Next Step:\*\* Implement the corresponding \*\*Frontend (\`fusion-app\`) changes for Phase 2\*\*. Ready?

Okay, let's implement the **Frontend (fusion-app) changes for Phase 2**.

**Goal:** Enable the UI elements and logic to support the agent integration: mode switching in WhatsAppView, differentiating agent messages, and handling command execution results in ChatGPTView.

---

## **Code Updates for Frontend (fusion-app) Phase 2 Logic**

**1\. Update Zustand Store (useFusionStore.ts)**

* Add state for chatModes.  
* Add action for setChatMode (already present, just ensure it works).  
* Potentially add state/actions for tracking command job status if implementing polling/WS updates for that.

**fusion\_app/src/store/useFusionStore.ts**

     import { create } from 'zustand';  
import { devtools, persist } from 'zustand/middleware'; // Added persist  
import { shallow } from 'zustand/shallow';  
import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/types/whatsapp';  
import { logger } from '@/utils/logger';  
import apiClient from '@/lib/apiClient';

type ViewMode \= 'whatsapp' | 'chatgpt';  
type WebsocketStatus \= 'disconnected' | 'connecting' | 'connected' | 'error';  
type ChatMode \= 'human' | 'agent';

// Structure to store chat-specific modes  
interface ChatModes {  
    \[chatId: string\]: ChatMode;  
}

interface FusionState {  
  // UI State  
  activeView: ViewMode;  
  setActiveView: (view: ViewMode) \=\> void;  
  flipView: () \=\> void;

  // WebSocket State  
  websocketStatus: WebsocketStatus;  
  setWebsocketStatus: (status: WebsocketStatus) \=\> void;

  // WhatsApp State  
  chats: WhatsAppChatAPI\[\];  
  activeChatId: string | null;  
  messages: { \[chatId: string\]: WhatsAppMessageAPI\[\] };  
  isChatsLoading: boolean;  
  isMessagesLoading: boolean;  
  chatModes: ChatModes; // \<-- NEW: Store mode per chat

  // WhatsApp Actions  
  setChats: (chats: WhatsAppChatAPI\[\]) \=\> void;  
  setActiveChatId: (chatId: string | null) \=\> void;  
  setMessagesForChat: (chatId: string, messages: WhatsAppMessageAPI\[\]) \=\> void;  
  addMessageToChat: (chatId: string, message: WhatsAppMessageAPI) \=\> void;  
  updateMessageStatusInChat: (chatId: string, messageId: string, status: string, wami?: string | null) \=\> void; // Allow null wami  
  setChatMode: (chatId: string, mode: ChatMode) \=\> void; // \<-- Action for mode  
  setIsChatsLoading: (loading: boolean) \=\> void;  
  setIsMessagesLoading: (loading: boolean) \=\> void;  
  fetchChats: () \=\> Promise\<void\>;  
  fetchMessages: (chatId: string) \=\> Promise\<void\>;  
  sendHumanMessage: (chatId: string, content: string) \=\> Promise\<boolean\>; // Action for sending human message  
  changeChatMode: (chatId: string, mode: ChatMode) \=\> Promise\<boolean\>; // Action to call API for mode change

  // Auth State (Basic Example \- move to dedicated store later if complex)  
  authToken: string | null;  
  isAuthenticated: boolean;  
  setAuthToken: (token: string | null) \=\> void;  
  login: (username: string, password: string) \=\> Promise\<boolean\>;  
  logout: () \=\> void;  
}

export const useFusionStore \= create\<FusionState\>()(  
  // Wrap with devtools and persist middleware  
  devtools(  
    persist( // Persist parts of the state to localStorage  
      (set, get) \=\> ({  
        // UI State  
        activeView: 'whatsapp',  
        setActiveView: (view) \=\> set({ activeView: view }),  
        flipView: () \=\> set((state) \=\> ({ activeView: state.activeView \=== 'whatsapp' ? 'chatgpt' : 'whatsapp' })),

        // WebSocket State  
        websocketStatus: 'disconnected',  
        setWebsocketStatus: (status) \=\> set({ websocketStatus: status }),

        // WhatsApp State  
        chats: \[\],  
        activeChatId: null,  
        messages: {},  
        isChatsLoading: false,  
        isMessagesLoading: false,  
        chatModes: {}, // Initialize empty chat modes

        // WhatsApp Actions  
        setChats: (chats) \=\> {  
             // Also initialize chatModes from fetched chats  
             const initialModes: ChatModes \= {};  
             chats.forEach(chat \=\> {  
                 initialModes\[chat.id\] \= chat.mode || 'human'; // Default to human if mode missing  
             });  
            set({ chats: chats, isChatsLoading: false, chatModes: { ...get().chatModes, ...initialModes } }); // Merge modes  
        },  
        setActiveChatId: (chatId) \=\> {  
             // When changing chat, maybe fetch messages if not already loaded?  
             set({ activeChatId: chatId });  
             if (chatId && \!get().messages\[chatId\]) {  
                 get().fetchMessages(chatId); // Fetch messages for newly selected chat  
             }  
        },  
        setMessagesForChat: (chatId, messages) \=\> set((state) \=\> ({  
          messages: { ...state.messages, \[chatId\]: messages },  
          isMessagesLoading: false,  
        })),  
        addMessageToChat: (chatId, message) \=\> set((state) \=\> {  
          const chatMessages \= state.messages\[chatId\] || \[\];  
          // Check if message (by ID) already exists to prevent duplicates from WS/API race conditions  
          if (chatMessages.some(m \=\> m.id \=== message.id)) {  
             logger.debug(\`\[Store\] Message ${message.id} already exists in chat ${chatId}. Skipping add.\`);  
             return {}; // No change  
          }  
          // Add message and sort (ensure messages are always sorted by timestamp ascending)  
          const newMessages \= \[...chatMessages, message\].sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());  
          logger.debug(\`\[Store\] Adding message ${message.id} to chat ${chatId}\`);  
          return { messages: { ...state.messages, \[chatId\]: newMessages } };  
        }),  
        updateMessageStatusInChat: (chatId, messageId, status, wami) \=\> set((state) \=\> {  
          const chatMessages \= state.messages\[chatId\] || \[\];  
          let messageFound \= false;  
          const updatedMessages \= chatMessages.map(msg \=\> {  
            // Match by internal ID primarily, or by WAMI if internal ID not found (e.g., for agent replies)  
            if (msg.id \=== messageId || (wami && msg.id \=== wami)) {  
                 messageFound \= true;  
                 // Avoid overwriting a final status (read, failed) with a transient one (delivered)  
                 const currentStatusOrder \= \['pending\_queue', 'pending\_send', 'sent', 'delivered', 'read', 'failed\_send', 'failed\_system'\];  
                 const oldIndex \= currentStatusOrder.indexOf(msg.status || '');  
                 const newIndex \= currentStatusOrder.indexOf(status);  
                 if (newIndex \>= oldIndex || status.startsWith('failed')) { // Update if newer status or failure  
                     return { ...msg, status: status, id: wami || msg.id }; // Update ID only if WAMI is new/different? Be careful.  
                 } else {  
                      return msg; // Keep existing (newer) status  
                 }  
            }  
            return msg;  
          });  
          if (\!messageFound) {  
             logger.warn(\`\[Store\] Message ID ${messageId} (WAMI: ${wami}) not found in chat ${chatId} for status update.\`);  
             return {}; // No change if message not found  
          }  
          return { messages: { ...state.messages, \[chatId\]: updatedMessages } };  
        }),  
        setChatMode: (chatId, mode) \=\> set((state) \=\> ({  
          chatModes: { ...state.chatModes, \[chatId\]: mode },  
          // Also update the mode in the main chats array for consistency in ChatList  
          chats: state.chats.map(chat \=\> chat.id \=== chatId ? { ...chat, mode } : chat)  
        })),  
        setIsChatsLoading: (loading) \=\> set({ isChatsLoading: loading }),  
        setIsMessagesLoading: (loading) \=\> set({ isMessagesLoading: loading }),

        // Actions with API Calls  
        fetchChats: async () \=\> {  
          const { setIsChatsLoading, setChats } \= get();  
          if (get().isChatsLoading) return; // Prevent multiple fetches  
          setIsChatsLoading(true);  
          logger.log('\[Store\] Fetching chats...');  
          try {  
            const response \= await apiClient.get\<WhatsAppChatAPI\[\]\>('/whatsapp/chats?limit=100');  
            const sortedChats \= response.data.sort((a, b) \=\> {  
                const tsA \= a.last\_interaction\_at ? new Date(a.last\_interaction\_at).getTime() : (a.last\_message\_ts ? new Date(a.last\_message\_ts).getTime() : 0);  
                const tsB \= b.last\_interaction\_at ? new Date(b.last\_interaction\_at).getTime() : (b.last\_message\_ts ? new Date(b.last\_message\_ts).getTime() : 0);  
                return tsB \- tsA; // Descending by last interaction or last message  
            });  
            setChats(sortedChats);  
            logger.success('\[Store\] Chats fetched successfully.');  
          } catch (error) {  
            logger.error('\[Store\] Failed to fetch chats:', error);  
            set({ isChatsLoading: false });  
          }  
        },  
        fetchMessages: async (chatId: string) \=\> {  
           if (\!chatId || get().isMessagesLoading) return;  
          const { setIsMessagesLoading, setMessagesForChat } \= get();  
          setIsMessagesLoading(true);  
           logger.log(\`\[Store\] Fetching messages for chat ${chatId}...\`);  
          try {  
            // TODO: Implement pagination logic using before\_ts\_iso if needed  
            const response \= await apiClient.get\<WhatsAppMessageAPI\[\]\>(\`/whatsapp/chats/${chatId}/messages?limit=50\`);  
            const sortedMessages \= response.data.sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());  
            setMessagesForChat(chatId, sortedMessages);  
            logger.success(\`\[Store\] Messages fetched successfully for chat ${chatId}.\`);  
          } catch (error) {  
            logger.error(\`\[Store\] Failed to fetch messages for chat ${chatId}:\`, error);  
            set({ isMessagesLoading: false });  
          }  
        },  
         // Send message (called by human user from input)  
         sendHumanMessage: async (chatId: string, content: string): Promise\<boolean\> \=\> {  
             if (\!chatId || \!content) return false;  
             logger.log(\`\[Store\] Sending human message to chat ${chatId}...\`);  
             try {  
                  // Construct WA ID from chat ID (assuming chat ID is the number)  
                  const recipientWaId \= chatId.replace(/\\D/g, ''); // Remove non-digits  
                  if (\!recipientWaId) throw new Error("Invalid chat ID format for recipient.");

                  const payload \= { recipient\_wa\_id: recipientWaId, content: content, type: 'text' };  
                  const response \= await apiClient.post('/whatsapp/send', payload);  
                  // Optimistic update can be done here or rely on WS broadcast from backend  
                   logger.success(\`\[Store\] Send message API call successful for chat ${chatId}. Internal ID: ${response.data?.internal\_message\_id}\`);  
                  return true;  
             } catch (error: any) {  
                  logger.error(\`\[Store\] Failed to send human message for chat ${chatId}:\`, error);  
                  // Return false or throw error for UI feedback  
                  return false;  
             }  
         },  
          // Change chat mode (human/agent)  
          changeChatMode: async (chatId: string, mode: ChatMode): Promise\<boolean\> \=\> {  
              if (\!chatId) return false;  
              logger.log(\`\[Store\] Setting mode to ${mode} for chat ${chatId}...\`);  
              try {  
                  const response \= await apiClient.post(\`/whatsapp/chats/${chatId}/mode\`, { mode });  
                   if (response.data?.status \=== 'updated' || response.data?.status \=== 'no\_change') {  
                       // Update store state locally based on successful API call  
                       get().setChatMode(chatId, mode);  
                       logger.success(\`\[Store\] Mode for chat ${chatId} set to ${mode}.\`);  
                       return true;  
                   } else {  
                       throw new Error(response.data?.details || "Failed to update mode status");  
                   }  
              } catch (error: any) {  
                   logger.error(\`\[Store\] Failed to change mode for chat ${chatId}:\`, error);  
                   return false;  
              }  
          },

        // \--- Auth State & Actions \---  
        authToken: localStorage.getItem('authToken') || null, // Load initial token  
        isAuthenticated: \!\!localStorage.getItem('authToken'), // Basic check  
        setAuthToken: (token) \=\> {  
             if (token) {  
                 localStorage.setItem('authToken', token);  
                 set({ authToken: token, isAuthenticated: true });  
             } else {  
                  localStorage.removeItem('authToken');  
                  set({ authToken: null, isAuthenticated: false });  
             }  
        },  
        login: async (username, password) \=\> {  
             logger.log(\`\[Store\] Attempting login for: ${username}\`);  
             try {  
                const formData \= new URLSearchParams();  
                formData.append('username', username);  
                formData.append('password', password);  
                const response \= await apiClient.post('/auth/login', formData, { headers: { 'Content-Type': 'application/x-www-form-urlencoded' }});  
                const token \= response.data?.access\_token;  
                if (token) {  
                     get().setAuthToken(token);  
                     logger.success(\`\[Store\] Login successful for: ${username}\`);  
                     return true;  
                } else { throw new Error("No token received"); }  
             } catch (error) {  
                  logger.error('\[Store\] Login failed:', error);  
                  get().setAuthToken(null); // Ensure logout on failure  
                  return false;  
             }  
        },  
        logout: () \=\> {  
             logger.log('\[Store\] Logging out.');  
             get().setAuthToken(null);  
             // Optionally clear other user-related state here  
             set({ activeChatId: null, chats: \[\], messages: {}, chatModes: {} });  
        },  
      }),  
      {  
        name: 'fusion-app-store', // Unique name for localStorage persistence  
        // Specify parts of the state to persist  
        partialize: (state) \=\> ({  
           activeView: state.activeView,  
           // Persist auth token, but maybe not full isAuthenticated flag?  
           authToken: state.authToken,  
           isAuthenticated: state.isAuthenticated,  
           // Avoid persisting large message/chat objects directly unless needed  
           // activeChatId: state.activeChatId // Persist last active chat?  
        }),  
        // Optional: Use different storage (like sessionStorage)  
        // storage: createJSONStorage(() \=\> sessionStorage),  
      }  
    )  
  )  
);

// \--- Selectors \---  
export const useActiveChatMessages \= () \=\> useFusionStore(state \=\> state.messages\[state.activeChatId || ''\] || \[\], shallow);  
export const useActiveChat \= () \=\> useFusionStore(state \=\> state.chats.find(c \=\> c.id \=== state.activeChatId), shallow);  
export const useChatMode \= (chatId: string | null) \=\> useFusionStore(state \=\> chatId ? state.chatModes\[chatId\] || 'human' : 'human');  
export const useIsAuthenticated \= () \=\> useFusionStore(state \=\> state.isAuthenticated);  
   

*Self-Correction:* Added persist middleware. Added basic auth state/actions. Added actions for sending messages and changing mode via API. Refined message/chat updates. Improved selectors. Added shallow to more selectors. Fetch messages on setActiveChatId. Added sorting to fetchChats.

---

**2\. Update WhatsAppView.tsx**

* Use Zustand store for state (chats, messages, activeChatId).  
* Fetch data using store actions.  
* Add Mode indicator and button.  
* Call store action sendHumanMessage on send.  
* Call store action changeChatMode on mode toggle.  
* Use useChatMode selector to disable input.

     // fusion\_app/src/components/WhatsAppView.tsx  
'use client';

import React, { useState, useEffect, useRef, useCallback, useMemo } from 'react';  
import {  
    useFusionStore,  
    useActiveChatMessages,  
    useActiveChat,  
    useChatMode  
} from '@/store/useFusionStore';  
import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/store/useFusionStore';  
import { logger } from '@/utils/logger';  
import { UserCircleIcon, Cog6ToothIcon, UserGroupIcon, PaperAirplaneIcon, ClockIcon, CheckIcon, CheckBadgeIcon, ArrowPathIcon } from '@heroicons/react/24/outline'; // Using outline for status  
import { shallow } from 'zustand/shallow';

// \--- Chat List Component \---  
const ChatList \= React.memo(() \=\> { // Memoize ChatList  
    const { chats, activeChatId, setActiveChatId, isChatsLoading, fetchChats } \= useFusionStore(state \=\> ({  
        chats: state.chats,  
        activeChatId: state.activeChatId,  
        setActiveChatId: state.setActiveChatId,  
        isChatsLoading: state.isChatsLoading,  
        fetchChats: state.fetchChats, // Get fetch action  
    }), shallow);

     // Fetch chats on initial mount if not already loading/loaded  
     useEffect(() \=\> {  
         if (chats.length \=== 0 && \!isChatsLoading) {  
             fetchChats();  
         }  
     }, \[fetchChats, chats.length, isChatsLoading\]);

    if (isChatsLoading && chats.length \=== 0\) {  
         return \<div className="p-4 text-center text-wa-text-secondary animate-pulse"\>Loading chats...\</div\>;  
    }  
    if (\!chats.length && \!isChatsLoading) {  
        return \<div className="p-4 text-center text-wa-text-secondary"\>No active chats found.\</div\>;  
    }

    return (  
        \<nav className="overflow-y-auto border-r border-wa-header flex-grow"\> {/\* flex-grow needed \*/}  
             {/\* Refresh Button \*/}  
             \<div className="p-2 border-b border-wa-header"\>  
                 \<button onClick={fetchChats} disabled={isChatsLoading} className="w-full text-xs p-1 bg-gray-700 hover:bg-gray-600 rounded disabled:opacity-50 flex items-center justify-center"\>  
                     \<ArrowPathIcon className={\`w-3 h-3 mr-1 ${isChatsLoading ? 'animate-spin' : ''}\`} /\>  
                     Refresh Chats  
                 \</button\>  
             \</div\>  
            {chats.map((chat) \=\> (  
                \<button  
                    key={chat.id}  
                    onClick={() \=\> setActiveChatId(chat.id)}  
                    className={\`w-full flex items-center px-3 py-3 text-left hover:bg-wa-header transition-colors duration-150 ${  
                        activeChatId \=== chat.id ? 'bg-wa-header' : ''  
                    }\`}  
                    aria-current={activeChatId \=== chat.id ? 'page' : undefined}  
                \>  
                    \<div className="flex-shrink-0 mr-3"\> \<UserCircleIcon className="w-10 h-10 text-gray-500" /\> \</div\>  
                    \<div className="flex-grow overflow-hidden"\>  
                        \<h3 className="font-semibold truncate text-wa-text-primary"\>{chat.contact\_name || chat.id}\</h3\>  
                        \<p className="text-xs text-wa-text-secondary truncate"\>  
                            {chat.mode \=== 'agent' ? \<span className="font-bold text-sky-400"\>\[Agent\]\</span\> : ''} Last msg...  
                        \</p\>  
                    \</div\>  
                    \<div className="flex flex-col items-end ml-2 text-xs text-wa-text-secondary flex-shrink-0"\>  
                        \<span\>{chat.last\_message\_ts ? new Date(chat.last\_message\_ts).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' }) : ''}\</span\>  
                         {chat.unread\_count && chat.unread\_count \> 0 ? ( \<span className="mt-1 px-1.5 py-0.5 bg-green-500 text-white rounded-full text-\[10px\] font-bold"\>{chat.unread\_count}\</span\>) : null}  
                    \</div\>  
                \</button\>  
            ))}  
        \</nav\>  
    );  
});  
ChatList.displayName \= 'ChatList'; // Add display name for React DevTools

// \--- Message Bubble Component \---  
const MessageBubble \= React.memo(({ msg }: { msg: WhatsAppMessageAPI }) \=\> {  
    // (Component remains the same as before, renders message bubble with status icons)  
    const isMe \= msg.sender\_id?.startsWith('employee:') || msg.sender\_id \=== 'agent';  
    const isAgent \= msg.sender\_id \=== 'agent';  
    const alignment \= isMe ? 'justify-end' : 'justify-start';  
    const bgColor \= isMe ? (isAgent ? 'bg-sky-800/90' : 'bg-wa-bubble-me') : 'bg-wa-bubble-them';  
    const renderStatusIcon \= () \=\> {  
         if (\!isMe || isAgent) return null;  
         switch (msg.status) {  
             case 'pending\_queue': return \<ClockIcon className="w-3 h-3 text-gray-400" title="Queued" /\>;  
             case 'pending\_send': return \<PaperAirplaneIcon className="w-3 h-3 text-gray-400 transform \-rotate-45" title="Sending..." /\>;  
             case 'sent': return \<CheckIcon className="w-4 h-4 text-gray-400" title="Sent" /\>;  
             case 'delivered': return \<CheckBadgeIcon className="w-4 h-4 text-gray-400" title="Delivered" /\>;  
             case 'read': return \<CheckBadgeIcon className="w-4 h-4 text-sky-400" title="Read" /\>;  
             case 'failed\_send': case 'failed\_system': return \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4 text-red-400" title={\`Failed: ${msg.status}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="M12 9v3.75m9-.75a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-9 3.75h.008v.008H12v-.008Z" /\>\</svg\>;  
             default: return null;  
         }  
     };  
     return (  
          \<div className={\`flex ${alignment} mb-1.5 group\`}\> {/\* Added group for potential hover effects \*/}  
              \<div className={\`relative max-w-\[75%\] py-1.5 px-3 rounded-lg shadow-md ${bgColor}\`}\>  
                  {isAgent && \<span className="block text-\[10px\] font-bold text-sky-300 opacity-80 mb-0.5"\>Agent\</span\>}  
                  \<p className={\`text-sm whitespace-pre-wrap break-words ${isAgent ? 'opacity-90': ''}\`}\>{msg.content}\</p\>  
                  \<div className={\`text-\[10px\] opacity-60 mt-1 flex items-center space-x-1 ${isMe ? 'justify-end' : 'justify-start'}\`}\>  
                     \<span\>{new Date(msg.timestamp).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' })}\</span\>  
                     {renderStatusIcon()}  
                  \</div\>  
              \</div\>  
          \</div\>  
     );  
});  
MessageBubble.displayName \= 'MessageBubble';

// \--- Message Input Component \---  
const MessageInput \= React.memo(({ chatId }: { chatId: string | null }) \=\> { // Memoized  
    const \[inputValue, setInputValue\] \= useState('');  
    const \[isSending, setIsSending\] \= useState(false);  
    const sendHumanMessage \= useFusionStore(state \=\> state.sendHumanMessage);  
    const currentMode \= useChatMode(chatId); // Get mode from Zustand  
    const disabled \= currentMode \=== 'agent' || isSending || \!chatId;

    const handleSend \= async (e?: React.FormEvent) \=\> {  
        e?.preventDefault();  
        const textToSend \= inputValue.trim();  
        if (\!textToSend || \!chatId || disabled) return;

        setIsSending(true);  
        const success \= await sendHumanMessage(chatId, textToSend);  
        if (success) {  
            setInputValue(''); // Clear input only on successful API call  
        } else {  
            // Optionally show an error message to the user here  
             alert('Failed to send message. Please try again.');  
        }  
        setIsSending(false);  
    };

    return (  
         \<footer className="bg-wa-input p-2 flex items-center flex-shrink-0 border-t border-wa-header"\>  
            {/\* Icons \*/}  
             \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className={\`w-6 h-6 mx-2 ${disabled ? 'text-gray-600' : 'text-wa-icon hover:text-wa-text-primary cursor-pointer'}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="M15.182 15.182a4.5 4.5 0 0 1-6.364 0M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM9.75 9.75c0 .414-.168.75-.375.75S9 10.164 9 9.75 9.168 9 9.375 9s.375.336.375.75Zm+4.5 0c0 .414-.168.75-.375.75S13.5 10.164 13.5 9.75s.168-.75.375-.75.375.336.375.75Z" /\>\</svg\>  
             \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className={\`w-6 h-6 mr-2 transform \-rotate-45 ${disabled ? 'text-gray-600' : 'text-wa-icon hover:text-wa-text-primary cursor-pointer'}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="m18.375 12.739-7.693 7.693a4.5 4.5 0 0 1-6.364-6.364l10.94-10.94A3 3 0 1 1 19.5 7.372L8.552 18.32m.009-.01-.01.01m5.699-9.941-7.687 7.687a1.5 1.5 0 0 0 2.122 2.122l7.687-7.687-2.122-2.122Z" /\>\</svg\>

            \<form onSubmit={handleSend} className="flex-grow flex items-center"\>  
                \<input  
                    type="text"  
                    value={inputValue}  
                    onChange={(e) \=\> setInputValue(e.target.value)}  
                    placeholder={currentMode \=== 'agent' ? "Agent is handling this chat..." : "Type a message"}  
                    disabled={disabled}  
                    className="flex-grow px-4 py-2 rounded-full bg-wa-input-field text-wa-text-primary focus:outline-none border border-transparent placeholder-wa-text-secondary disabled:opacity-60 disabled:cursor-not-allowed"  
                    aria-label="Message input"  
                /\>  
                \<button  
                    type="submit"  
                    disabled={disabled || \!inputValue.trim()}  
                    className="ml-3 p-2 text-wa-icon hover:text-wa-text-primary disabled:opacity-50 disabled:cursor-not-allowed"  
                    aria-label="Send message"  
                \>  
                     \<PaperAirplaneIcon className="w-6 h-6" /\>  
                \</button\>  
            \</form\>  
         \</footer\>  
    );  
});  
MessageInput.displayName \= 'MessageInput';

// \--- Main WhatsApp View Component \---  
export const WhatsAppView \= () \=\> {  
    const { activeChatId, setActiveChatId, fetchMessages, isMessagesLoading } \= useFusionStore(state \=\> ({  
        activeChatId: state.activeChatId,  
        setActiveChatId: state.setActiveChatId,  
        fetchMessages: state.fetchMessages,  
        isMessagesLoading: state.isMessagesLoading,  
    }), shallow);

    const messages \= useActiveChatMessages();  
    const activeChat \= useActiveChat(); // Get the full active chat object  
    const currentMode \= useChatMode(activeChatId); // Get mode for the active chat  
    const changeChatMode \= useFusionStore(state \=\> state.changeChatMode);  
    const \[isChangingMode, setIsChangingMode\] \= useState(false);

    const messagesEndRef \= useRef\<HTMLDivElement\>(null);

    // Fetch messages when activeChatId changes  
    useEffect(() \=\> {  
        if (activeChatId) {  
            logger.log(\`\[WhatsAppView\] Active chat changed: ${activeChatId}. Fetching messages...\`);  
            fetchMessages(activeChatId);  
        }  
        // Scroll to bottom when chat changes? Or wait for messages? Wait is better.  
    }, \[activeChatId, fetchMessages\]);

    // Scroll to bottom when messages change  
    useEffect(() \=\> {  
        // Delay scroll slightly to allow DOM update after new message added  
        const timer \= setTimeout(() \=\> {  
             messagesEndRef.current?.scrollIntoView({ behavior: "smooth" });  
        }, 100);  
        return () \=\> clearTimeout(timer);  
    }, \[messages\]); // Dependency on messages array

    const handleModeToggle \= async () \=\> {  
        if (\!activeChatId || isChangingMode) return;  
        const newMode \= currentMode \=== 'human' ? 'agent' : 'human';  
        setIsChangingMode(true);  
        logger.log(\`\[WhatsAppView\] Requesting mode change to ${newMode} for chat ${activeChatId}\`);  
        const success \= await changeChatMode(activeChatId, newMode);  
        if (\!success) {  
             alert(\`Failed to switch mode to ${newMode}. Please try again.\`);  
        }  
        // State update handled by Zustand/WS broadcast now  
        setIsChangingMode(false);  
    };

    return (  
        \<div className="flex h-full bg-wa-bg text-wa-text-primary"\>  
            {/\* Sidebar: Chat List \*/}  
            \<aside className="w-1/3 min-w-\[300px\] max-w-\[400px\] flex flex-col bg-wa-bg border-r border-wa-header"\>  
                {/\* Sidebar Header \*/}  
                \<header className="bg-wa-header p-3 h-\[60px\] flex items-center flex-shrink-0 border-b border-gray-700"\>  
                    \<h2 className="text-lg font-semibold"\>Chats\</h2\>  
                    {/\* Add other header elements like filter/menu if needed \*/}  
                \</header\>  
                \<ChatList /\>  
            \</aside\>

            {/\* Main Chat Area \*/}  
            \<section className="flex-grow flex flex-col bg-wa-chat-bg"\>  
                {\!activeChatId ? (  
                    \<div className="flex-grow flex items-center justify-center text-wa-text-secondary text-center px-10"\>  
                         \<div\>  
                             \<UserGroupIcon className="w-20 h-20 mx-auto text-gray-600 mb-4" /\>  
                             \<p\>Select a chat from the list to view messages or start a new conversation.\</p\>  
                         \</div\>  
                    \</div\>  
                ) : (  
                    \<div className="flex flex-col h-full overflow-hidden"\>  
                        {/\* Chat Header \*/}  
                        \<header className="bg-wa-header p-3 flex items-center shadow z-10 flex-shrink-0 h-\[60px\] border-b border-gray-700"\>  
                            {/\* Contact Info \*/}  
                            \<div className="flex-grow flex items-center overflow-hidden"\>  
                                 \<UserCircleIcon className="w-8 h-8 text-gray-500 mr-3 flex-shrink-0" /\>  
                                 \<div className="overflow-hidden"\>  
                                     \<h2 className="font-semibold truncate"\>{activeChat?.contact\_name || activeChatId}\</h2\>  
                                     \<p className={\`text-xs ${currentMode \=== 'agent' ? 'text-sky-400 font-medium' : 'text-wa-text-secondary'}\`}\>  
                                         Mode: {currentMode \=== 'agent' ? 'Agent Active' : 'Human'}  
                                     \</p\>  
                                 \</div\>  
                            \</div\>  
                             {/\* Action Icons & Mode Toggle \*/}  
                             \<div className="flex items-center space-x-3 ml-auto"\>  
                                 \<button  
                                     onClick={handleModeToggle}  
                                     disabled={isChangingMode}  
                                     className={\`p-1 rounded-full transition-colors ${isChangingMode ? 'animate-pulse' : 'hover:bg-gray-700'}\`}  
                                     title={\`Switch to ${currentMode \=== 'human' ? 'Agent' : 'Human'} Mode\`}  
                                 \>  
                                     \<Cog6ToothIcon className={\`w-6 h-6 ${currentMode \=== 'agent' ? 'text-sky-400' : 'text-wa-icon'}\`} /\>  
                                 \</button\>  
                                \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6 text-wa-icon hover:text-wa-text-primary cursor-pointer"\>\<path strokeLinecap="round" strokeLinejoin="round" d="m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.196 5.196a7.5 7.5 0 0 0 10.607 10.607Z" /\>\</svg\>  
                                \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6 text-wa-icon hover:text-wa-text-primary cursor-pointer"\>\<path strokeLinecap="round" strokeLinejoin="round" d="M12 6.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5ZM12 12.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5ZM12 18.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5Z" /\>\</svg\>  
                            \</div\>  
                        \</header\>

                        {/\* Message List \*/}  
                        \<main className="flex-grow overflow-y-auto p-4"\>  
                            {isMessagesLoading ? (  
                                \<div className="text-center py-10 text-wa-text-secondary animate-pulse"\>Loading messages...\</div\>  
                            ) : messages.length \=== 0 ? (  
                                 \<div className="text-center py-10 text-wa-text-secondary"\>No messages in this chat yet.\</div\>  
                            ) : (  
                                messages.map((msg) \=\> \<MessageBubble key={msg.id} msg={msg} /\>)  
                            )}  
                            \<div ref={messagesEndRef} className="h-1" /\> {/\* Scroll target \*/}  
                        \</main\>

                        {/\* Message Input \*/}  
                         \<MessageInput chatId={activeChatId} /\>  
                    \</div\>  
                )}  
            \</section\>  
        \</div\>  
    );  
};  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

*Self-Correction:* Broke UI into sub-components. Used Zustand selectors (useActiveChatMessages, useActiveChat, useChatMode). Added logic to fetch messages when chat changes. Added Mode toggle button and API call via store action. Disabled input based on mode from store. Memoized components. Improved loading/empty states. Added refresh button for chats.

---

**3\. Update ChatGPTView.tsx**

* Use apiClient for the API call.  
* Handle API errors more gracefully.  
* (Optional) Add UI to display job\_id and potentially poll/listen for updates later.

     // fusion\_app/src/components/ChatGPTView.tsx  
'use client';

import React, { useState, useEffect, useRef, useCallback } from 'react';  
import { motion } from 'framer-motion';  
import apiClient from '@/lib/apiClient'; // Use API client  
import { logger } from '@/utils/logger';  
import type { CommandResponse } from '@/types/command'; // Import type  
import { UserIcon, CpuChipIcon, ExclamationTriangleIcon } from '@heroicons/react/24/solid'; // Icons

// Mock Voice Orb  
const VoiceOrbNoir \= () \=\> (  
    \<motion.div  
        initial={{ scale: 1, opacity: 0.6 }}  
        animate={{ scale: \[1, 1.1, 1\], opacity: \[0.6, 0.8, 0.6\] }}  
        transition={{ duration: 3, repeat: Infinity, ease: "easeInOut" }}  
        className="absolute bottom-16 left-5 md:bottom-20 md:left-10 w-16 h-16 md:w-20 md:h-20 rounded-full bg-gradient-radial from-noir-accent to-blue-900/30 shadow-\[0\_0\_15px\_theme('colors.noir-accent'),\_0\_0\_25px\_rgba(0,240,255,0.3)\] opacity-60 \-z-10"  
        aria-hidden="true"  
     /\>  
);

interface DisplayMessageGPT {  
    id: string;  
    text: string;  
    role: 'user' | 'assistant' | 'system' | 'error';  
    timestamp: number;  
    jobId?: string | null;  
    details?: Record\<string, any\> | null;  
    status?: string; // Store status like 'completed', 'failed', 'executing'  
}

export const ChatGPTView \= () \=\> {  
    const \[history, setHistory\] \= useState\<DisplayMessageGPT\[\]\>(\[\]);  
    const \[inputValue, setInputValue\] \= useState('');  
    const \[isLoading, setIsLoading\] \= useState(false);  
    const messagesEndRef \= useRef\<HTMLDivElement\>(null);

    const scrollToBottom \= () \=\> { messagesEndRef.current?.scrollIntoView({ behavior: "smooth" }); };  
    useEffect(scrollToBottom, \[history\]);

    // Add message to history helper  
    const addHistory \= useCallback((role: DisplayMessageGPT\['role'\], text: string, jobId?: string | null, details?: Record\<string, any\> | null, status?: string) \=\> {  
        setHistory(prev \=\> \[...prev, { id: \`gpt\_${role}\_${Date.now()}\_${Math.random()}\`, role, text, timestamp: Date.now(), jobId, details, status }\]);  
    }, \[\]);

    const handleSendMessage \= async (e?: React.FormEvent) \=\> {  
        e?.preventDefault();  
        const prompt \= inputValue.trim();  
        if (\!prompt || isLoading) return;

        setIsLoading(true);  
        setInputValue('');  
        addHistory('user', prompt); // Add user prompt

        try {  
            logger.log(\`\[ChatGPTView\] Sending command: ${prompt}\`);  
            // Call the backend /command endpoint using apiClient  
            const response \= await apiClient.post\<CommandResponse\>('/command', { prompt });  
            const data \= response.data; // Already parsed by axios  
            logger.log('\[ChatGPTView\] Command response received:', data);

            addHistory(  
                data.status \=== 'failed' ? 'error' : 'assistant', // Map status to role  
                data.message,  
                data.job\_id,  
                data.details,  
                data.status // Store status  
            );

            if (data.job\_id && (data.status \=== 'accepted' || data.status \=== 'executing')) {  
                 logger.info(\`\[ChatGPTView\] Task ${data.job\_id} running async. Need polling/WS for final result.\`);  
                 // TODO: Implement status polling or WebSocket listener here  
            }

        } catch (error: any) {  
            logger.error("\[ChatGPTView\] Failed to send command:", error);  
            // error object structure depends on apiClient interceptor  
            const errorMsg \= error?.detail || error?.message || "Failed to execute command.";  
            addHistory('error', \`Error: ${errorMsg}\`);  
        } finally {  
            setIsLoading(false);  
        }  
    };

    // \--- UI using Tailwind \---  
    return (  
        \<div className="flex flex-col h-full bg-noir-bg text-noir-text font-mono overflow-hidden"\>  
            {/\* Header \*/}  
            \<header className="p-3 border-b border-noir-border text-center flex-shrink-0"\>  
                 \<h2 className="text-sm uppercase tracking-widest text-gray-400"\>PromptOS Agent Interface\</h2\>  
            \</header\>

            {/\* Message List \*/}  
            \<main className="flex-grow overflow-y-auto p-4 space-y-4 relative scrollbar-thin scrollbar-thumb-gray-700 scrollbar-track-transparent"\>  
                 \<VoiceOrbNoir /\>

                {history.map((turn) \=\> (  
                    \<div key={turn.id} className={\`flex items-start space-x-3 ${turn.role \=== 'user' ? 'justify-end' : 'justify-start'}\`}\>  
                        {/\* Icon based on role \*/}  
                        {turn.role \!== 'user' && (  
                             \<div className="flex-shrink-0 w-6 h-6 rounded-full flex items-center justify-center bg-gray-700 mt-1"\>  
                                {turn.role \=== 'assistant' && \<CpuChipIcon className="w-4 h-4 text-sky-400" /\>}  
                                {turn.role \=== 'error' && \<ExclamationTriangleIcon className="w-4 h-4 text-red-400" /\>}  
                                {turn.role \=== 'system' && \<Cog6ToothIcon className="w-4 h-4 text-gray-500" /\>}  
                             \</div\>  
                        )}  
                         \<div  
                            className={\`max-w-\[85%\] py-2 px-4 rounded-md whitespace-pre-wrap shadow-md ${  
                                turn.role \=== 'user' ? 'bg-sky-900/80' :  
                                turn.role \=== 'assistant' ? 'bg-gray-800/80' :  
                                turn.role \=== 'error' ? 'bg-red-800/60 text-red-200' :  
                                'bg-gray-900/50 text-gray-500 italic' // System  
                            }\`}  
                        \>  
                            \<p className="text-sm"\>{turn.text}\</p\>  
                             {/\* Display Job ID, Status, and Details \*/}  
                             {(turn.jobId || turn.status || turn.details) && (  
                                 \<div className="mt-2 pt-1 border-t border-gray-600/50 text-xs opacity-70 space-y-1"\>  
                                     {turn.status && turn.status \!== 'completed' && \<div\>Status: \<span className="font-semibold"\>{turn.status}\</span\>\</div\>}  
                                     {turn.jobId && \<div\>Job ID: \<code className="text-xs bg-black/30 px-1 rounded"\>{turn.jobId}\</code\>\</div\>}  
                                     {turn.details && \<div className="mt-1"\>Details: \<pre className="text-\[11px\] bg-black/20 p-1 rounded overflow-x-auto"\>{JSON.stringify(turn.details, null, 2)}\</pre\>\</div\>}  
                                 \</div\>  
                             )}  
                        \</div\>  
                         {turn.role \=== 'user' && (  
                             \<div className="flex-shrink-0 w-6 h-6 rounded-full flex items-center justify-center bg-sky-900 mt-1"\>  
                                 \<UserIcon className="w-4 h-4 text-sky-300" /\>  
                             \</div\>  
                        )}  
                    \</div\>  
                ))}  
                 \<div ref={messagesEndRef} className="h-1" /\> {/\* Scroll target \*/}  
            \</main\>

             {/\* Input Area \*/}  
             \<footer className="p-3 bg-noir-bg border-t border-noir-border flex-shrink-0"\>  
                \<form onSubmit={handleSendMessage} className="flex items-center space-x-2"\>  
                    \<textarea  
                        value={inputValue}  
                        onChange={(e) \=\> setInputValue(e.target.value)}  
                        placeholder="Enter command for PromptOS..."  
                        disabled={isLoading}  
                        rows={1}  
                        className="flex-grow px-4 py-2 rounded-md bg-noir-input-bg text-noir-text focus:outline-none focus:ring-2 focus:ring-noir-accent border border-noir-border placeholder-gray-500 disabled:opacity-50 resize-none scrollbar-thin scrollbar-thumb-gray-600 scrollbar-track-transparent"  
                        onKeyDown={(e) \=\> { if (e.key \=== 'Enter' && \!e.shiftKey) { e.preventDefault(); handleSendMessage(e as any); } // Basic auto-resize e.currentTarget.style.height \= 'auto'; e.currentTarget.style.height \= \`${Math.min(e.currentTarget.scrollHeight, 150)}px\`; }} // Limit height  
                        style={{ maxHeight: '150px' }} // Max height via style  
                        aria-label="Command Input"  
                    /\>  
                    \<button  
                        type="submit"  
                        disabled={isLoading || \!inputValue.trim()}  
                        className="px-4 py-2 bg-noir-input-bg text-noir-accent rounded-md border border-noir-border hover:border-noir-accent focus:outline-none focus:ring-2 focus:ring-noir-accent disabled:opacity-50 disabled:cursor-not-allowed self-end" // Align button bottom for textarea  
                        aria-label="Send Command"  
                    \>  
                        {isLoading ? \<ArrowPathIcon className="w-5 h-5 animate-spin" /\> : \<PaperAirplaneIcon className="w-5 h-5" /\>}  
                    \</button\>  
                \</form\>  
             \</footer\>  
        \</div\>  
    );  
};

// Import icons  
import { Cog6ToothIcon, ArrowPathIcon } from '@heroicons/react/24/outline';  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END

*Self-Correction:* Used apiClient. Added icons for roles. Improved display of job ID/details/status. Added loading indicator to send button. Improved textarea auto-resize and styling.

---

**4\. Update App.tsx (Ensure Auth Handling)**

*The previous version of App.tsx already handled basic auth state. Ensure it's using the Zustand store if you moved auth logic there, or keep the local state as needed.*

**fusion\_app/src/App.tsx (Potentially using Zustand for Auth)**

     import React, { useEffect } from 'react';  
import { FusionShell } from './components/FusionShell';  
import { Login } from './components/Login';  
import { useFusionStore } from './store/useFusionStore'; // Use Zustand store  
import { logger } from './utils/logger';

function App() {  
  // Get auth state and actions from Zustand  
  const { isAuthenticated, setAuthToken, login } \= useFusionStore(state \=\> ({  
      isAuthenticated: state.isAuthenticated,  
      setAuthToken: state.setAuthToken,  
      login: state.login // Assuming login action exists  
  }));  
  const \[isLoadingAuth, setIsLoadingAuth\] \= useState\<boolean\>(true);

  useEffect(() \=\> {  
    // Initial check for token (Zustand persist might handle this)  
    const token \= localStorage.getItem('fusion-app-store') // Check persisted store  
       ? JSON.parse(localStorage.getItem('fusion-app-store')\!).state.authToken  
       : null;

    if (token) {  
      logger.log('\[App\] Found existing token in persisted state.');  
      // Optionally validate token here? setAuthToken handles setting isAuthenticated  
      // setAuthToken(token); // Re-affirm auth state if needed  
    } else {  
       logger.log('\[App\] No persisted auth token found.');  
        setAuthToken(null); // Ensure logged out state if no token  
    }  
    setIsLoadingAuth(false);  
  }, \[setAuthToken\]); // Depend on setAuthToken

  const handleLoginSuccess \= () \=\> {  
    // Zustand action already updated state via login() or setAuthToken()  
    logger.log('\[App\] Login successful callback triggered.');  
  };

  if (isLoadingAuth) {  
      return \<div className="flex items-center justify-center h-screen bg-gray-900 text-white"\>Initializing...\</div\>;  
  }

  return (  
    isAuthenticated ? \<FusionShell /\> : \<Login onLoginSuccess={handleLoginSuccess} /\>  
  );  
}

export default App;  
     
IGNORE\_WHEN\_COPYING\_START  
content\_copy download   
Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript  
IGNORE\_WHEN\_COPYING\_END  
---

**Summary of Frontend Phase 2 Changes:**

* **Zustand Store:** Enhanced with chatModes state and actions to call APIs (sendHumanMessage, changeChatMode, login, logout). Persist middleware added.  
* **WebSocket Hook:** Connects on mount, handles basic message types (new\_whatsapp\_message, whatsapp\_message\_status, whatsapp\_chat\_mode\_update), includes keep-alive ping.  
* **FusionShell:** Initializes WebSocket connection and fetches initial chats on successful connection. Displays WS status.  
* **WhatsAppView:**  
  * Uses Zustand for state management.  
  * Displays chat list fetched from API.  
  * Fetches and displays messages for the selected chat.  
  * Receives real-time updates via WebSocket hook/Zustand.  
  * Includes UI for displaying and changing human/agent mode, calling the backend API via Zustand action.  
  * Disables input when in agent mode.  
  * Calls sendHumanMessage Zustand action to send messages.  
*   
* **ChatGPTView:**  
  * Uses apiClient to call the /command endpoint.  
  * Displays the response from the backend, including status and job ID.  
*   
* **Login/App:** Basic JWT authentication flow implemented.

Now, both the backend and frontend have the necessary pieces for Phase 1 (human WhatsApp) and the control mechanisms for Phase 2 (agent mode switching and command execution). The next step is rigorous testing and then implementing the *actual agent logic* within the Celery tasks in the backend (Phase 2 backend logic).

You're too kind\! I'm glad we're making good progress.

Alright, let's move on to \*\*implementing the core Agent Logic in the Backend (Phase 2 \- Backend Tasks)\*\*.

\*\*Goal:\*\* Make the agent actually \*do\* something meaningful when it processes commands or WhatsApp messages.

\*\*Tasks:\*\*

1\.  \*\*\`app/worker/tasks\_whatsapp.py\` \- \`\_process\_agent\_message\_async\`:\*\*

    \*   Flesh out the logic to:

        \*   Fetch chat history reliably.

        \*   Prepare a well-structured prompt for the \`ai\_service\` including history and system instructions.

        \*   Call \`ai\_service.generate\_chat\_response\`.

        \*   Handle the AI response (save, enqueue send task, broadcast).

        \*   Implement robust error handling for each step.

2\.  \*\*\`app/worker/tasks\_agent.py\` \- \`process\_agent\_command\_task\`:\*\*

    \*   Implement more sophisticated intent interpretation (maybe a dedicated prompt or fine-tuned model later, but basic LLM call for now).

    \*   Ensure context/parameters are correctly passed to the action function from \`ACTION\_MAP\`.

    \*   Handle the result from the action function properly.

3\.  \*\*\`app/tools/basic\_actions.py\`:\*\*

    \*   Implement the \`summarize\_chat\` action fully, using the AI service for summarization.

    \*   Implement another simple action, maybe \`lookup\_order\_status\` (mocked initially, just returns a fixed string based on context). This demonstrates parameter passing.

4\.  \*\*\`app/services/ai\_service.py\` (Optional Refinement):\*\*

    \*   Consider adding specific methods like \`interpret\_intent\` or \`summarize\_text\` that use tailored prompts, rather than just the generic \`generate\_chat\_response\`.

Let's refine these task implementations.

\---

\*\*Code Updates for Backend Phase 2 Agent Logic\*\*

\---

\*\*1. Update \`app/worker/tasks\_whatsapp.py\`\*\*

\*   Implement the \`\_process\_agent\_message\_async\` helper function fully.

\`\`\`python

\# promptos\_backend/app/worker/tasks\_whatsapp.py

from app.worker.celery\_app import celery\_app

from loguru import logger

from app.core.logging\_config import trace\_id\_var

import uuid

import asyncio

from datetime import datetime, timezone

from typing import List, Optional, Dict, Any

\# Import necessary services and DB client/models

from app.services import ai\_service, whatsapp\_service \# Use the service layer

from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase

from app.websocket.connection\_manager import manager as ws\_manager

from app.models.whatsapp import WhatsAppMessageAPI \# For broadcasting formatted msg

from app.core.config import settings \# Import settings if needed (e.g., default prompts)

\# Define collection names consistently

WHATSAPP\_CHATS\_COLLECTION \= "whatsapp\_chats"

WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Placeholder for Vox Fallback \---

async def trigger\_vox\_fallback(user\_id: str, reason: str \= "processing\_error", message\_id: str | None \= None, trace\_id: str | None \= None):

     \# (Same stub as before)

     log \= logger.bind(trace\_id=trace\_id, service="VoxFallback")

     log.warning(f"\[FALLBACK TRIGGERED\] Reason: '{reason}' for User: '{user\_id}', MsgID: {message\_id}. (MOCK)")

     await asyncio.sleep(0.1)

\# \--- Async Helper for Agent Processing \---

async def \_process\_agent\_message\_async(db: AsyncIOMotorDatabase, chat\_id: str, message\_id: str, log: logger):

    """Asynchronous helper containing the core agent processing logic for WhatsApp."""

    \# 1\. Fetch incoming message & history

    log.debug("Fetching message and chat history from MongoDB...")

    incoming\_message\_doc\_task \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find\_one({"\_id": message\_id})

    \# Fetch recent text-based history (user and agent), oldest first for context

    history\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(

        {"chat\_id": chat\_id, "\_id": {"$ne": message\_id}, "type": {"$in": \["text", "text\_agent\_response", "text\_response"\]}},

        {"\_id": 0, "sender\_id": 1, "content": 1, "type": 1} \# Project needed fields

    ).sort("timestamp", 1).limit(15) \# Get up to 15 recent messages, oldest first

    history\_docs\_task \= history\_cursor.to\_list(length=15)

    \# Await concurrently

    message\_doc, history\_docs \= await asyncio.gather(

        incoming\_message\_doc\_task, history\_docs\_task

    )

    if not message\_doc:

        log.error("Incoming message document not found in DB. Cannot process.")

        raise ValueError("Incoming message not found") \# Raise error to fail task

    if message\_doc.get("type") \!= "text":

         log.warning(f"Agent processing skipped: Incoming type '{message\_doc.get('type')}' \!= 'text'.")

         return {"status": "skipped", "reason": "unsupported\_message\_type"}

    incoming\_content \= message\_doc.get("content")

    if not incoming\_content:

         log.error("Incoming message content is empty.")

         raise ValueError("Incoming message content empty")

    \# 2\. Format messages for AI Service (OpenAI format)

    log.debug(f"Formatting {len(history\_docs)} history messages for AI...")

    \# TODO: Load system prompt dynamically based on chat settings or context

    system\_prompt \= "You are 'PromptOS Agent', a customer support assistant communicating via WhatsApp. Be concise, helpful, and address the user directly. Maintain a friendly and professional tone."

    ai\_messages: List\[ai\_service.OpenAIMessage\] \= \[{"role": "system", "content": system\_prompt}\]

    for msg in history\_docs:

        \# Map sender ID to role more carefully

        sender \= msg.get("sender\_id", "unknown")

        role \= "assistant" if sender \== "agent" else "user" \# Treat employee messages as 'user' for context? Or 'assistant'? Depends on goal. Assuming 'user' for now if not 'agent'.

        content \= msg.get("content", "")

        if content: ai\_messages.append({"role": role, "content": content})

    \# Add the current incoming user message

    ai\_messages.append({"role": "user", "content": incoming\_content})

    \# log.debug(f"Formatted AI messages: {ai\_messages}") \# Be careful logging PII from history

    \# 3\. Call AI Service

    log.info("Calling AI service to generate response...")

    try:

         ai\_response\_text \= await ai\_service.generate\_chat\_response(

             ai\_messages,

             stream=False, \# Don't stream for internal processing

             \# Optionally override model if needed based on chat context

             \# model\_override="gpt-4o"

         )

         if not isinstance(ai\_response\_text, str) or not ai\_response\_text.strip():

             raise ValueError("AI service returned empty or invalid response")

         ai\_response\_text \= ai\_response\_text.strip()

         log.success(f"AI response generated: '{ai\_response\_text\[:100\]}...'")

    except Exception as ai\_err:

         log.error(f"AI service call failed: {ai\_err}", exc\_info=True)

         \# Trigger fallback \*before\* raising to ensure it runs if task fails immediately after

         await trigger\_vox\_fallback(chat\_id, reason="agent\_llm\_failed", message\_id=message\_id, trace\_id=trace\_id\_var.get())

         raise ai\_err \# Reraise to fail the Celery task and trigger retry

    \# 4\. Save AI response to MongoDB

    response\_id \= f"agent\_resp\_{message\_id}\_{uuid.uuid4().hex\[:8\]}" \# More unique ID

    agent\_message\_doc \= {

        "\_id": response\_id, "chat\_id": chat\_id, "sender\_id": "agent",

        "recipient\_id": chat\_id, "content": ai\_response\_text, "type": "text\_agent\_response",

        "timestamp": datetime.now(timezone.utc), "status": "pending\_send",

        "responseToId": message\_id, "createdAt": datetime.now(timezone.utc)

    }

    insert\_result \= await db\[WHATSAPP\_MESSAGES\_COLLECTION\].insert\_one(agent\_message\_doc)

    \# Validate insertion before proceeding

    if not insert\_result.inserted\_id:

        log.error("Failed to insert agent response into MongoDB.")

        raise IOError("Failed to save agent response to DB")

    log.info(f"Agent response saved to MongoDB with ID: {insert\_result.inserted\_id}")

    \# 5\. Enqueue task to send the message via Meta API

    log.info("Enqueueing task to send agent response via WhatsApp API...")

    recipient\_wa\_id\_match \= chat\_id.split(':') \# Assuming chat\_id might be "whatsapp:+1..." or just number

    recipient\_wa\_id\_numeric \= recipient\_wa\_id\_match\[-1\] \# Get last part (the number)

    if not recipient\_wa\_id\_numeric.isdigit():

        log.error(f"Could not extract numeric WA ID from chat\_id '{chat\_id}'. Cannot enqueue send task.")

        await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": response\_id}, {"$set": {"status": "failed\_system\_bad\_recipient"}})

        await trigger\_vox\_fallback(chat\_id, reason="agent\_send\_enqueue\_failed", message\_id=message\_id, trace\_id=trace\_id\_var.get())

        raise ValueError("Invalid chat\_id format for sending message")

    else:

        \# Enqueue the send task

        celery\_app.send\_task(

            "app.worker.tasks\_whatsapp.send\_whatsapp\_message",

            args=\[recipient\_wa\_id\_numeric, ai\_response\_text, response\_id\], \# Pass agent response ID

            kwargs={"trace\_id": trace\_id\_var.get()} \# Pass trace ID

            \# queue='whatsapp\_sending' \# Optional: route to specific queue

        )

        log.info("Send task enqueued.")

    \# 6\. Broadcast agent response via WebSocket to FusionApp UI

    try:

        \# Re-fetch the saved doc to ensure all fields are present for validation? Optional.

        \# Or directly use the constructed dict if confident

        api\_message \= WhatsAppMessageAPI.model\_validate(agent\_message\_doc)

        await ws\_manager.broadcast({

            "type": "new\_whatsapp\_message",

            "payload": api\_message.model\_dump(by\_alias=True, exclude\_none=True)

        })

        log.info("Agent response broadcasted via WebSocket.")

    except Exception as ws\_broadcast\_err:

        \# Log error but don't fail the whole task just because broadcast failed

        log.error(f"Failed to broadcast agent response via WebSocket: {ws\_broadcast\_err}")

    \# 7\. Update incoming message status to show it was processed by agent

    await db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(

         {"\_id": message\_id},

         {"$set": {"processing\_status": "agent\_responded", "processedAt": datetime.now(timezone.utc)}} \# Add processedAt

    )

    log.debug(f"Marked incoming message {message\_id} as agent\_responded.")

    return {"status": "success", "response\_message\_id": response\_id}

\# \--- Main Celery Task Function \---

@celery\_app.task(bind=True, name="whatsapp.process\_agent\_message", max\_retries=2, default\_retry\_delay=60, acks\_late=True)

def process\_agent\_whatsapp\_message(self, chat\_id: str, message\_id: str, trace\_id: str | None \= None):

    """Celery task wrapper for processing an incoming WA message in agent mode."""

    current\_trace\_id \= trace\_id or str(uuid.uuid4())

    token \= trace\_id\_var.set(current\_trace\_id)

    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, chat\_id=chat\_id, incoming\_msg\_id=message\_id)

    log.info("Executing agent processing task wrapper.")

    db: AsyncIOMotorDatabase \= get\_database()

    try:

        \# Use asyncio.run to execute the async logic

        result \= asyncio.run(

            \_process\_agent\_message\_async(db, chat\_id, message\_id, log)

        )

        log.info("Agent processing task completed successfully via wrapper.")

        return result

    except Exception as e:

        log.exception("Error during agent processing task execution (caught in wrapper).")

        \# Update incoming message status if possible

        try:

            async def update\_error\_status():

                \# Ensure DB connection is available or get new one if needed

                async\_db \= get\_database() \# Get instance again if loop was lost

                await async\_db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one(

                    {"\_id": message\_id},

                    {"$set": {"processing\_status": "agent\_error", "processedAt": datetime.now(timezone.utc)},

                     "$addToSet": {"internal\_flags": "agent\_processing\_failed"}}

                )

            asyncio.run(update\_error\_status())

            log.info(f"Updated incoming message {message\_id} status to agent\_error.")

        except Exception as db\_update\_err:

             log.error(f"Failed to update incoming message {message\_id} with agent error status in wrapper: {db\_update\_err}")

        \# Trigger fallback

        asyncio.run(trigger\_vox\_fallback(chat\_id, reason="agent\_processing\_error", message\_id=message\_id, trace\_id=current\_trace\_id))

        \# Handle Celery retries

        try:

            retry\_countdown \= int((self.default\_retry\_delay or 60\) \* (2 \*\* self.request.retries))

            log.warning(f"Retrying task in {retry\_countdown} seconds (Attempt {self.request.retries \+ 1}/{self.max\_retries}).")

            self.retry(exc=e, countdown=retry\_countdown)

        except self.MaxRetriesExceededError:

            log.error("Max retries exceeded for agent WhatsApp processing task.")

            \# Return failure status to Celery result backend

            return {"status": "failed", "reason": "max\_retries\_exceeded", "error": str(e)}

        except Exception as retry\_err:

             log.exception(f"Failed to initiate retry: {retry\_err}")

             \# Reraise original exception if retry mechanism fails, Celery marks as failed

             raise e

    finally:

        trace\_id\_var.reset(token)

\# \--- Task for Sending Message via Meta API \---

@celery\_app.task(bind=True, name="whatsapp.send\_message", max\_retries=4, default\_retry\_delay=60, acks\_late=True, reject\_on\_worker\_lost=True)

def send\_whatsapp\_message(self, recipient\_wa\_id: str, message\_text: str, internal\_message\_id: str, trace\_id: str | None \= None):

    """Celery task to send WA message via service and update status."""

    \# (Logic remains the same as implemented in Phase 1 update)

    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)

    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, recipient=recipient\_wa\_id, internal\_msg\_id=internal\_message\_id)

    log.info(f"Executing task to send WhatsApp message..."); db \= get\_database(); new\_status \= "failed\_send"; wami: Optional\[str\] \= None

    try:

        success, wami \= asyncio.run(whatsapp\_service.send\_whatsapp\_text\_message(recipient\_wa\_id, message\_text))

        new\_status \= "sent" if success else "failed\_send"; log.info(f"WhatsApp API send result: Success={success}, WAMI={wami}")

        update\_data \= {"status": new\_status, "status\_timestamp": datetime.now(timezone.utc)};

        if success and wami: update\_data\["official\_wami"\] \= wami

        update\_result \= asyncio.run(db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": internal\_message\_id}, {"$set": update\_data}))

        if update\_result.matched\_count \> 0:

             log.info(f"Updated msg {internal\_message\_id} status to '{new\_status}'."); chat\_id\_for\_ws \= recipient\_wa\_id \# User receiving the message is the chat ID context

             async def broadcast\_status(): await ws\_manager.broadcast({"type": "whatsapp\_message\_status", "payload": {"id": internal\_message\_id, "chat\_id": chat\_id\_for\_ws, "status": new\_status, "wami": wami, "timestamp": datetime.now(timezone.utc).isoformat()}})

             asyncio.run(broadcast\_status()); log.debug("Status update broadcasted.")

        else: log.warning(f"Could not find msg {internal\_message\_id} to update status.")

        if not success: raise RuntimeError(f"Meta API failed send (internal ID: {internal\_message\_id})")

        return {"status": "success", "wami": wami}

    except Exception as e:

        log.exception("Error executing send WA message task."); try: asyncio.run(db\[WHATSAPP\_MESSAGES\_COLLECTION\].update\_one({"\_id": internal\_message\_id, "status": {"$nin": \["failed\_send"\]}}, {"$set": {"status": "failed\_send", "status\_timestamp": datetime.now(timezone.utc)}}))

        except Exception as db\_upd\_err: log.error(f"Failed to update msg {internal\_message\_id} to 'failed\_send': {db\_upd\_err}")

        try: retry\_countdown \= int((self.default\_retry\_delay or 60\) \* (2 \*\* self.request.retries)); log.warning(f"Retrying task in {retry\_countdown}s (Attempt {self.request.retries \+ 1}/{self.max\_retries})."); self.retry(exc=e, countdown=retry\_countdown)

        except self.MaxRetriesExceededError: log.error("Max retries exceeded for send WA msg."); return {"status": "failed", "reason": "max\_retries\_exceeded", "error": str(e)}

        except Exception as retry\_err: log.exception(f"Failed to initiate retry: {retry\_err}"); raise e

    finally: trace\_id\_var.reset(token)

\`\`\`

\---

\*\*2. Update \`app/api/endpoints/whatsapp.py\`\*\*

\*   Ensure the \`/mode\` endpoint implementation is present and correct.

\`\`\`python

\# promptos\_backend/app/api/endpoints/whatsapp.py

\# ... (keep imports and other endpoints as generated in the previous Phase 1 update) ...

\# \--- Endpoint to Set Chat Mode \---

@router.post("/chats/{chat\_id}/mode", response\_model=ChatModeResponse, tags=\["WhatsApp"\], summary="Set human/agent mode")

async def set\_chat\_mode\_endpoint(

    chat\_id: str \= Path(..., description="Chat ID (User's WA ID, no prefix)", pattern=r"^\\d+$"), \# Validate path param is numeric

    payload: ChatModePayload, \# Validates payload has mode='human' or 'agent'

    current\_user: CurrentUser \# Requires JWT Auth

):

    """Sets the processing mode (human or agent) for a specific WhatsApp chat."""

    mongo\_chat\_id \= chat\_id \# Use validated path param as ID in Mongo

    trace\_id \= trace\_id\_var.get() or str(uuid.uuid4())

    log \= logger.bind(trace\_id=trace\_id, user=current\_user.username, api\_endpoint="/whatsapp/chats/{id}/mode POST", chat\_id=mongo\_chat\_id)

    log.info(f"Request received to set chat '{mongo\_chat\_id}' mode to '{payload.mode}'.")

    \# TODO: Add authorization check \- Can current\_user modify this chat?

    try:

        db \= get\_database()

        \# Find the chat and update its mode

        update\_result \= await db\[WHATSAPP\_CHATS\_COLLECTION\].update\_one(

            {"\_id": mongo\_chat\_id},

            {"$set": {

                "mode": payload.mode,

                "last\_mode\_change\_by": current\_user.username, \# Record who changed it

                "last\_mode\_change\_at": datetime.now(timezone.utc)

            }}

            \# Don't use upsert=True, we only want to update existing chats

        )

        if update\_result.matched\_count \== 0:

            log.warning("Chat not found for mode update.")

            raise HTTPException(status\_code=status.HTTP\_404\_NOT\_FOUND, detail="Chat not found")

        status\_msg \= "updated"

        if update\_result.modified\_count \== 0:

             log.info(f"Chat mode was already '{payload.mode}'. No database change made.")

             status\_msg \= "no\_change" \# Indicate no change occurred

        else:

             log.success(f"Chat mode successfully updated to '{payload.mode}'.")

        \# Broadcast mode change via WebSocket to update UIs

        await ws\_manager.broadcast({

            "type": "whatsapp\_chat\_mode\_update",

            "payload": {"chat\_id": mongo\_chat\_id, "mode": payload.mode}

        })

        log.debug("Broadcasted mode change via WebSocket.")

        return ChatModeResponse(chat\_id=mongo\_chat\_id, new\_mode=payload.mode, status=status\_msg)

    except Exception as e:

        log.exception(f"Error updating mode for chat {mongo\_chat\_id}.")

        raise HTTPException(status\_code=status.HTTP\_500\_INTERNAL\_SERVER\_ERROR, detail="Failed to update chat mode.")

\# ... (keep other endpoints: webhook, send, get chats, get messages) ...

\# \--- Need datetime, timezone, uuid, asyncio for helpers/endpoints \---

from datetime import datetime, timezone

import uuid

import asyncio

\`\`\`

\---

\*\*3. Update \`app/worker/tasks\_agent.py\`\*\*

\*   Implement basic intent routing and call an example action.

\`\`\`python

\# promptos\_backend/app/worker/tasks\_agent.py

from app.worker.celery\_app import celery\_app

from loguru import logger

from app.core.logging\_config import trace\_id\_var

import uuid

import asyncio

from typing import Dict, Any, Optional

\# Import agent engine and tools/actions

try:

    from app.services import ai\_service \# For intent interpretation

    from app.tools.basic\_actions import ACTION\_MAP \# Import the map

    ENGINE\_AVAILABLE \= True

    logger.info("Agent engine dependencies loaded successfully.")

except ImportError as e:

     logger.error(f"Could not import agent dependencies, agent tasks may fail: {e}", exc\_info=True)

     ENGINE\_AVAILABLE \= False

     \# Define dummy functions/map if import fails

     async def dummy\_ai\_call(\*args, \*\*kwargs): return "unknown"

     ai\_service \= type('obj', (object,), {'generate\_chat\_response': dummy\_ai\_call})()

     async def dummy\_action(\*args, \*\*kwargs): return {"success": False, "message": "Action unavailable"}

     ACTION\_MAP \= {"default": dummy\_action}

@celery\_app.task(bind=True, name="agent.process\_command", max\_retries=2, default\_retry\_delay=30, acks\_late=True)

def process\_agent\_command\_task(self, prompt: str, user\_id: str | None \= None, context: dict | None \= None, trace\_id: str | None \= None):

    """Celery task: Interpret command intent and execute the corresponding action."""

    \# (Setup logging context \- same as before)

    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)

    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, user\_id=user\_id or "N/A", prompt\_preview=prompt\[:80\]+"...")

    log.info("Received agent command task for processing.")

    if not ENGINE\_AVAILABLE: log.error("Agent engine unavailable."); return {"status": "error", "message": "Agent engine unavailable"}

    intent \= "unknown"; action\_result: Dict\[str, Any\] \= {"success": False, "message": "No action taken."}

    try:

        \# 1\. Interpret Intent (using AI Service)

        \# Use asyncio.run to call the async AI function from sync Celery task

        try:

            log.debug("Interpreting command intent via AI Service...")

            \# More specific prompt for action mapping

            intent\_prompt \= f"Identify the main action requested in the command below. Respond ONLY with the action keyword from this list: {', '.join(ACTION\_MAP.keys())} or 'unknown'. Command: \\"{prompt}\\""

            intent\_response \= asyncio.run(

                ai\_service.generate\_chat\_response(\[{"role": "user", "content": intent\_prompt}\], stream=False, use\_gemini\_fallback=False)

            )

            if isinstance(intent\_response, str):

                intent \= intent\_response.strip().lower().replace(" ", "\_").split('.')\[0\] \# Clean up aggressively

                \# Validate against known actions

                if intent not in ACTION\_MAP:

                     log.warning(f"LLM returned intent '{intent}' not found in ACTION\_MAP. Defaulting to 'unknown'.")

                     intent \= "unknown"

                log.info(f"Interpreted intent: '{intent}'")

            else:

                log.warning("Intent interpretation returned non-string."); intent \= "interpretation\_failed"

        except Exception as intent\_err:

            log.error(f"Intent interpretation failed: {intent\_err}"); intent \= "interpretation\_failed"

        \# 2\. Execute Action based on Intent

        action\_func \= ACTION\_MAP.get(intent)

        if action\_func:

            log.info(f"Executing action for intent '{intent}'...")

            \# Prepare context for the action

            action\_context \= context if context else {}

            action\_context\['original\_prompt'\] \= prompt \# Ensure original prompt is available

            action\_context\['user\_id'\] \= user\_id \# Pass user ID if needed by action

            \# Run the async action function using asyncio.run

            action\_result \= asyncio.run(action\_func(action\_context))

            log.success(f"Action '{intent}' executed. Success: {action\_result.get('success')}")

        elif intent \== "unknown" or intent \== "interpretation\_failed":

             action\_result \= {"success": False, "message": f"Could not determine a clear action for your command: '{prompt}'"}

             log.warning(f"No specific action taken for intent '{intent}'.")

        else: \# Intent recognized but not mapped

             action\_result \= {"success": False, "message": f"Action '{intent}' is recognized but not implemented yet."}

             log.error(f"Action function not found for valid intent: '{intent}'. Check ACTION\_MAP.")

        \# 3\. Format Final Result

        final\_result \= {

            "status": "completed" if action\_result.get("success") else "failed",

            "intent\_detected": intent,

            "message": action\_result.get("message", "Action finished."), \# Provide default message

            "details": action\_result.get("details"), \# Pass details from action if any

            "job\_id": self.request.id \# Include job ID in final result

        }

        log.debug(f"Final task result: {final\_result}")

        \# TODO: Broadcast final result via WebSocket (using Redis Pub/Sub or similar)

        \# redis\_client.publish("command\_results", json.dumps(final\_result))

        return final\_result

    except Exception as e:

        log.exception("Error encountered while processing agent command.")

        \# (Retry logic \- same as before)

        try: retry\_countdown \= int((self.default\_retry\_delay or 30\) \* (2 \*\* self.request.retries)); log.warning(f"Retrying task in {retry\_countdown}s (Attempt {self.request.retries \+ 1}/{self.max\_retries})."); self.retry(exc=e, countdown=retry\_countdown)

        except self.MaxRetriesExceededError: log.error("Max retries exceeded."); return {"status": "failed", "message": "Task failed after max retries.", "error": str(e)}

        except Exception as retry\_err: log.exception(f"Failed to initiate retry: {retry\_err}"); raise e

    finally:

        trace\_id\_var.reset(token)

\# \--- Example Periodic Task \---

@celery\_app.task(name="agent.cleanup\_logs")

def cleanup\_logs\_task():

    """Example periodic task for cleaning up old logs or data."""

    \# (Logic remains the same \- implement actual cleanup)

    trace\_id \= str(uuid.uuid4()); token \= trace\_id\_var.set(trace\_id); log \= logger.bind(trace\_id=trace\_id, task\_name="agent.cleanup\_logs")

    try: log.info("Running periodic cleanup task (MOCK)..."); log.info("Cleanup task finished (MOCK)."); return {"status": "success"}

    except Exception as e: log.exception("Error during periodic cleanup task."); return {"status": "error", "detail": str(e)}

    finally: trace\_id\_var.reset(token)

\`\`\`

\---

\*\*4. Update \`app/tools/basic\_actions.py\`\*\*

\*   Implement \`summarize\_chat\` using \`ai\_service\`.

\*   Add a mock \`lookup\_order\_status\` action.

\`\`\`python

\# promptos\_backend/app/tools/basic\_actions.py

from loguru import logger

import asyncio

from app.core.logging\_config import trace\_id\_var

from app.db.mongo\_client import get\_database, AsyncIOMotorDatabase

from typing import Dict, Any, List, Optional \# Import List, Optional

import uuid

\# Import AI service for summarization

from app.services import ai\_service

WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\# \--- Placeholder Actions \---

async def sync\_env(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Placeholder: Simulates syncing environment configuration."""

    \# (Same stub logic as before)

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="sync\_env"); target \= context.get("target", "default") if context else "default"; log.info(f"Executing sync\_env for '{target}' (MOCK)..."); await asyncio.sleep(0.8); log.info("sync\_env completed (MOCK)."); return {"success": True, "message": f"Environment '{target}' synced (Mock)."}

async def push\_zip(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Placeholder: Simulates pushing a ZIP file."""

    \# (Same stub logic as before)

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="push\_zip"); file\_path \= context.get("file\_path", "N/A") if context else "N/A"; destination \= context.get("destination", "N/A") if context else "N/A"; log.info(f"Executing push\_zip: '{file\_path}' to '{destination}' (MOCK)..."); if file\_path \== "N/A" or destination \== "N/A": log.warning("Missing params."); return {"success": False, "message": "Missing file\_path or destination."}; await asyncio.sleep(0.4); log.info("push\_zip completed (MOCK)."); return {"success": True, "message": f"File '{file\_path}' pushed to '{destination}' (Mock)."}

async def generate\_architecture(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Placeholder: Simulates generating and deploying a service."""

    \# (Same stub logic as before)

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="generate\_architecture"); service\_type \= context.get("service\_type", "unknown") if context else "unknown"; specs \= context.get("specs", {}) if context else {}; log.info(f"Executing generate\_architecture: Type '{service\_type}', Specs: {specs} (MOCK)..."); await asyncio.sleep(2.5); mock\_url \= f"http://mock-svc-{service\_type}-{uuid.uuid4().hex\[:6\]}.local"; log.success("generate\_architecture completed (MOCK)."); return {"success": True, "message": f"Service '{service\_type}' generated/deployed (Mock).", "details": {"service\_url": mock\_url}}

\# \--- Implemented Example Action: Summarize Chat \---

async def summarize\_chat(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Action to summarize recent messages for a given WhatsApp chat ID."""

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="summarize\_chat")

    if not context: context \= {} \# Ensure context is a dict

    chat\_id \= context.get("chat\_id") or context.get("userId") \# Allow userId as alias

    num\_messages \= int(context.get("num\_messages", 5)) \# Default to 5, ensure int

    if not chat\_id:

        log.warning("Missing 'chat\_id' or 'userId' in context for summarize\_chat.")

        return {"success": False, "message": "Missing chat\_id parameter."}

    log.info(f"Summarizing last {num\_messages} messages for chat ID: {chat\_id}")

    try:

        db: AsyncIOMotorDatabase \= get\_database()

        \# Fetch recent messages (text based), oldest first for context continuity

        msg\_cursor \= db\[WHATSAPP\_MESSAGES\_COLLECTION\].find(

            {"chat\_id": chat\_id, "type": {"$in": \["text", "text\_agent\_response", "text\_response"\]}},

            {"content": 1, "sender\_id": 1, "\_id": 0}

        ).sort("timestamp", 1).limit(num\_messages) \# Sort ASC, limit

        messages \= await msg\_cursor.to\_list(length=num\_messages)

        if not messages:

            log.info("No text messages found to summarize.")

            return {"success": True, "message": "No recent text messages found for this chat."}

        \# Format conversation for the LLM

        conversation\_history \= \[\]

        for msg in messages:

            sender \= msg.get('sender\_id', 'Unknown')

            role \= "assistant" if sender \== "agent" else ("user" if sender \== chat\_id else f"employee:{sender.split(':')\[-1\]}") \# Basic role mapping

            conversation\_history.append(f"{role}: {msg.get('content', '')}")

        conversation\_text \= "\\n".join(conversation\_history)

        summary\_prompt \= f"Please provide a concise summary of the following WhatsApp conversation excerpt:\\n\\n---\\n{conversation\_text}\\n---\\n\\nSummary:"

        log.debug(f"Sending prompt for summarization:\\n{summary\_prompt}")

        \# Call AI service (ensure ai\_service is imported or handle potential import error)

        if not ai\_service.aclient\_openai and not ai\_service.gemini\_model:

             log.error("No AI clients configured for summarization.")

             return {"success": False, "message": "AI service not available."}

        summary\_result \= await ai\_service.generate\_chat\_response(\[{"role": "user", "content": summary\_prompt}\], stream=False)

        if isinstance(summary\_result, str) and summary\_result.strip():

             summary \= summary\_result.strip()

             log.success("Chat summary generated successfully.")

             return {"success": True, "message": "Summary generated.", "details": {"summary": summary}}

        else:

             log.error("Failed to generate summary from AI service (empty or invalid response).")

             return {"success": False, "message": "Failed to generate summary."}

    except Exception as e:

        log.exception(f"Error during chat summarization for {chat\_id}: {e}")

        return {"success": False, "message": f"Error summarizing chat: {e}"}

\# \--- New Mock Action: Lookup Order Status \---

async def lookup\_order\_status(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Placeholder: Simulates looking up an order status."""

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="lookup\_order\_status")

    if not context: context \= {}

    order\_id \= context.get("order\_id") or context.get("orderId") \# Allow different casing

    user\_id \= context.get("user\_id") \# Optional user context

    if not order\_id:

        log.warning("Missing 'order\_id' in context for lookup\_order\_status.")

        return {"success": False, "message": "Missing order\_id parameter."}

    log.info(f"Looking up status for order ID: {order\_id} (User: {user\_id or 'N/A'}) (MOCK)...")

    \# \--- TODO: Implement Real DB Lookup \---

    \# status \= await query\_order\_db(order\_id, user\_id)

    await asyncio.sleep(0.3) \# Simulate DB query

    \# Mock status based on order ID pattern

    if "FAIL" in order\_id.upper():

        mock\_status \= "Failed Delivery"

        success \= False

    elif "SHIP" in order\_id.upper():

        mock\_status \= "Shipped"

        success \= True

    else:

        mock\_status \= "Processing"

        success \= True

    \# \---

    log.info(f"Order status lookup completed (MOCK). Status: {mock\_status}")

    return {"success": success, "message": f"Status for order {order\_id} is: {mock\_status}.", "details": {"orderId": order\_id, "status": mock\_status}}

\# \--- Update ACTION\_MAP \---

ACTION\_MAP: Dict\[str, callable\] \= {

    "sync\_env": sync\_env,

    "push\_zip": push\_zip,

    "generate\_architecture": generate\_architecture,

    "summarize\_chat": summarize\_chat,

    "lookup\_order\_status": lookup\_order\_status, \# Add new action

    \# Add other actions here

}

\`\`\`

\---

\*\*Summary of Backend Phase 2 Logic Implementation:\*\*

\*   \*\*Agent WhatsApp Task:\*\* \`process\_agent\_whatsapp\_message\` now contains the core asynchronous logic (\`\_process\_agent\_message\_async\`) to fetch history, format it, call the real \`ai\_service\` for a response, save the agent's reply, enqueue the \*real\* send task (\`send\_whatsapp\_message\`), and broadcast the agent's reply via WebSocket.

\*   \*\*WhatsApp Mode API:\*\* The \`/whatsapp/chats/{chat\_id}/mode\` endpoint now correctly updates the mode in MongoDB and broadcasts the change.

\*   \*\*Agent Command Task:\*\* \`process\_agent\_command\_task\` attempts to interpret intent using \`ai\_service\` and calls the corresponding action function from the \`ACTION\_MAP\`.

\*   \*\*Basic Actions:\*\* Added \`summarize\_chat\` (which uses the DB and AI Service) and a mock \`lookup\_order\_status\` to the \`ACTION\_MAP\`.

The backend is now significantly more functional regarding the agent logic. The next step is to implement the corresponding \*\*Frontend (\`fusion-app\`) changes for Phase 2\*\* to interact with this new functionality (mode switching, agent message display, command execution display).

Okay, let's implement the **Frontend (fusion-app) changes for Phase 2**.

**Goal:** Update the UI and state management to handle agent mode switching, differentiate agent messages, and display results from agent commands.

---

## **Code Updates for Frontend (fusion-app) Phase 2 Logic**

**1\. Update Zustand Store (useFusionStore.ts)**

* No major structural changes needed here, as the actions (changeChatMode) and state (chatModes) were added in the previous frontend step. We just need to ensure they are used correctly by the components.

**fusion\_app/src/store/useFusionStore.ts**

     // (No significant changes needed from the previous version of useFusionStore.ts

// It already includes chatModes state and the changeChatMode action)

import { create } from 'zustand';

import { devtools, persist } from 'zustand/middleware';

import { shallow } from 'zustand/shallow';

import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/types/whatsapp'; // Use types

import { logger } from '@/utils/logger';

import apiClient from '@/lib/apiClient';

type ViewMode \= 'whatsapp' | 'chatgpt';

type WebsocketStatus \= 'disconnected' | 'connecting' | 'connected' | 'error';

export type ChatMode \= 'human' | 'agent'; // Export ChatMode type

interface ChatModes {

    \[chatId: string\]: ChatMode;

}

interface FusionState {

  // UI State

  activeView: ViewMode;

  setActiveView: (view: ViewMode) \=\> void;

  flipView: () \=\> void;

  // WebSocket State

  websocketStatus: WebsocketStatus;

  setWebsocketStatus: (status: WebsocketStatus) \=\> void;

  // WhatsApp State

  chats: WhatsAppChatAPI\[\];

  activeChatId: string | null;

  messages: { \[chatId: string\]: WhatsAppMessageAPI\[\] };

  isChatsLoading: boolean;

  isMessagesLoading: boolean;

  chatModes: ChatModes;

  // WhatsApp Actions

  setChats: (chats: WhatsAppChatAPI\[\]) \=\> void;

  setActiveChatId: (chatId: string | null) \=\> void;

  setMessagesForChat: (chatId: string, messages: WhatsAppMessageAPI\[\]) \=\> void;

  addMessageToChat: (chatId: string, message: WhatsAppMessageAPI) \=\> void;

  updateMessageStatusInChat: (chatId: string, messageId: string, status: string, wami?: string | null) \=\> void;

  setChatMode: (chatId: string, mode: ChatMode) \=\> void; // Action called by WS update or API success

  setIsChatsLoading: (loading: boolean) \=\> void;

  setIsMessagesLoading: (loading: boolean) \=\> void;

  fetchChats: () \=\> Promise\<void\>;

  fetchMessages: (chatId: string) \=\> Promise\<void\>;

  sendHumanMessage: (chatId: string, content: string) \=\> Promise\<boolean\>;

  changeChatMode: (chatId: string, mode: ChatMode) \=\> Promise\<boolean\>; // Action that CALLS the API

  // Auth State

  authToken: string | null;

  isAuthenticated: boolean;

  setAuthToken: (token: string | null) \=\> void;

  login: (username: string, password: string) \=\> Promise\<boolean\>;

  logout: () \=\> void;

}

export const useFusionStore \= create\<FusionState\>()(

  devtools(

    persist(

      (set, get) \=\> ({

        // UI State

        activeView: 'whatsapp',

        setActiveView: (view) \=\> set({ activeView: view }),

        flipView: () \=\> set((state) \=\> ({ activeView: state.activeView \=== 'whatsapp' ? 'chatgpt' : 'whatsapp' })),

        // WebSocket State

        websocketStatus: 'disconnected',

        setWebsocketStatus: (status) \=\> set({ websocketStatus: status }),

        // WhatsApp State

        chats: \[\],

        activeChatId: null,

        messages: {},

        isChatsLoading: false,

        isMessagesLoading: false,

        chatModes: {},

        // WhatsApp Actions

        setChats: (chats) \=\> {

             const initialModes: ChatModes \= {};

             chats.forEach(chat \=\> { initialModes\[chat.id\] \= chat.mode || 'human'; });

            set({ chats: chats, isChatsLoading: false, chatModes: { ...get().chatModes, ...initialModes } });

        },

        setActiveChatId: (chatId) \=\> {

             set({ activeChatId: chatId });

             if (chatId && \!get().messages\[chatId\]) { get().fetchMessages(chatId); }

        },

        setMessagesForChat: (chatId, messages) \=\> set((state) \=\> ({

          messages: { ...state.messages, \[chatId\]: messages }, isMessagesLoading: false,

        })),

        addMessageToChat: (chatId, message) \=\> set((state) \=\> {

          const chatMessages \= state.messages\[chatId\] || \[\];

          if (chatMessages.some(m \=\> m.id \=== message.id)) { return {}; }

          const newMessages \= \[...chatMessages, message\].sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());

          return { messages: { ...state.messages, \[chatId\]: newMessages } };

        }),

        updateMessageStatusInChat: (chatId, messageId, status, wami) \=\> set((state) \=\> {

          const chatMessages \= state.messages\[chatId\] || \[\]; let messageFound \= false;

          const updatedMessages \= chatMessages.map(msg \=\> {

            if (msg.id \=== messageId || (wami && msg.id \=== wami)) {

                 messageFound \= true;

                 const currentStatusOrder \= \['pending\_queue', 'pending\_send', 'sent', 'delivered', 'read', 'failed\_send', 'failed\_system'\];

                 const oldIndex \= currentStatusOrder.indexOf(msg.status || ''); const newIndex \= currentStatusOrder.indexOf(status);

                 if (newIndex \>= oldIndex || status.startsWith('failed')) { return { ...msg, status: status }; } // Don't update ID here unless absolutely necessary

                 else { return msg; }

            } return msg;

          });

          if (\!messageFound) { logger.warn(\`\[Store\] Msg ID ${messageId}(WAMI:${wami}) not found for status update.\`); return {}; }

          return { messages: { ...state.messages, \[chatId\]: updatedMessages } };

        }),

        // This action updates the state. Called by WS handler or changeChatMode on success.

        setChatMode: (chatId, mode) \=\> {

             logger.info(\`\[Store\] Updating local mode for chat ${chatId} to ${mode}\`);

             set((state) \=\> ({

                chatModes: { ...state.chatModes, \[chatId\]: mode },

                chats: state.chats.map(chat \=\> chat.id \=== chatId ? { ...chat, mode } : chat)

             }))

        },

        setIsChatsLoading: (loading) \=\> set({ isChatsLoading: loading }),

        setIsMessagesLoading: (loading) \=\> set({ isMessagesLoading: loading }),

        // Actions with API Calls

        fetchChats: async () \=\> { /\* ... same as before ... \*/

            const { setIsChatsLoading, setChats } \= get(); if (get().isChatsLoading) return; setIsChatsLoading(true); logger.log('\[Store\] Fetching chats...'); try { const response \= await apiClient.get\<WhatsAppChatAPI\[\]\>('/whatsapp/chats?limit=100'); const sortedChats \= response.data.sort((a, b) \=\> { const tsA \= a.last\_interaction\_at ? new Date(a.last\_interaction\_at).getTime() : (a.last\_message\_ts ? new Date(a.last\_message\_ts).getTime() : 0); const tsB \= b.last\_interaction\_at ? new Date(b.last\_interaction\_at).getTime() : (b.last\_message\_ts ? new Date(b.last\_message\_ts).getTime() : 0); return tsB \- tsA; }); setChats(sortedChats); logger.success('\[Store\] Chats fetched successfully.'); } catch (error) { logger.error('\[Store\] Failed to fetch chats:', error); set({ isChatsLoading: false }); }

        },

        fetchMessages: async (chatId: string) \=\> { /\* ... same as before ... \*/

            if (\!chatId || get().isMessagesLoading) return; const { setIsMessagesLoading, setMessagesForChat } \= get(); setIsMessagesLoading(true); logger.log(\`\[Store\] Fetching messages for chat ${chatId}...\`); try { const response \= await apiClient.get\<WhatsAppMessageAPI\[\]\>(\`/whatsapp/chats/${chatId}/messages?limit=50\`); const sortedMessages \= response.data.sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime()); setMessagesForChat(chatId, sortedMessages); logger.success(\`\[Store\] Messages fetched for chat ${chatId}.\`); } catch (error) { logger.error(\`\[Store\] Failed fetch messages for chat ${chatId}:\`, error); set({ isMessagesLoading: false }); }

        },

        sendHumanMessage: async (chatId: string, content: string): Promise\<boolean\> \=\> { /\* ... same as before ... \*/

             if (\!chatId || \!content) return false; logger.log(\`\[Store\] Sending human message to chat ${chatId}...\`); try { const recipientWaId \= chatId.replace(/\\D/g, ''); if (\!recipientWaId) throw new Error("Invalid chat ID format"); const payload \= { recipient\_wa\_id: recipientWaId, content: content, type: 'text' }; const response \= await apiClient.post('/whatsapp/send', payload); logger.success(\`\[Store\] Send msg API call successful for chat ${chatId}. Internal ID: ${response.data?.internal\_message\_id}\`); return true; } catch (error: any) { logger.error(\`\[Store\] Failed send human message for chat ${chatId}:\`, error); return false; }

        },

        // This action CALLS the API to change mode. setChatMode updates local state.

        changeChatMode: async (chatId: string, mode: ChatMode): Promise\<boolean\> \=\> {

              if (\!chatId) return false;

              logger.log(\`\[Store\] API Call: Setting mode to ${mode} for chat ${chatId}...\`);

              try {

                  const response \= await apiClient.post(\`/whatsapp/chats/${chatId}/mode\`, { mode });

                   if (response.data?.status \=== 'updated' || response.data?.status \=== 'no\_change') {

                       // State update will be triggered by the WebSocket broadcast confirmation

                       // OR we can call setChatMode here for immediate UI feedback (optimistic)

                       // get().setChatMode(chatId, mode); // Optimistic update

                       logger.success(\`\[Store\] API call to set mode for chat ${chatId} to ${mode} succeeded.\`);

                       return true;

                   } else { throw new Error(response.data?.details || "Failed API status"); }

              } catch (error: any) { logger.error(\`\[Store\] API call failed change mode for chat ${chatId}:\`, error); return false; }

        },

        // \--- Auth State & Actions \---

        authToken: null, // Initialize null, persist middleware will load from localStorage

        isAuthenticated: false,

        setAuthToken: (token) \=\> { /\* ... same as before ... \*/

             if (token) { localStorage.setItem('authToken', token); set({ authToken: token, isAuthenticated: true }); } else { localStorage.removeItem('authToken'); set({ authToken: null, isAuthenticated: false }); }

        },

        login: async (username, password) \=\> { /\* ... same as before ... \*/

            logger.log(\`\[Store\] Attempting login: ${username}\`); try { const formData \= new URLSearchParams(); formData.append('username', username); formData.append('password', password); const response \= await apiClient.post('/auth/login', formData, { headers: { 'Content-Type': 'application/x-www-form-urlencoded' }}); const token \= response.data?.access\_token; if (token) { get().setAuthToken(token); logger.success(\`\[Store\] Login OK: ${username}\`); return true; } else { throw new Error("No token received"); } } catch (error) { logger.error('\[Store\] Login failed:', error); get().setAuthToken(null); return false; }

        },

        logout: () \=\> { /\* ... same as before ... \*/

             logger.log('\[Store\] Logging out.'); get().setAuthToken(null); set({ activeChatId: null, chats: \[\], messages: {}, chatModes: {} });

        },

      }),

      { name: 'fusion-app-store', partialize: (state) \=\> ({ activeView: state.activeView, authToken: state.authToken, isAuthenticated: state.isAuthenticated, activeChatId: state.activeChatId }) }

    )

  )

);

// \--- Selectors \---

// (Selectors remain the same: useActiveChatMessages, useActiveChat, useChatMode, useIsAuthenticated)

export const useActiveChatMessages \= () \=\> useFusionStore(state \=\> state.messages\[state.activeChatId || ''\] || \[\], shallow);

export const useActiveChat \= () \=\> useFusionStore(state \=\> state.chats.find(c \=\> c.id \=== state.activeChatId), shallow);

export const useChatMode \= (chatId: string | null) \=\> useFusionStore(state \=\> chatId ? state.chatModes\[chatId\] || 'human' : 'human'); // Default to human if not set

export const useIsAuthenticated \= () \=\> useFusionStore(state \=\> state.isAuthenticated);

   

---

**2\. Update WhatsAppView.tsx**

* Add Mode Toggle Button and Indicator.  
* Call changeChatMode action on toggle.  
* Use useChatMode to disable input.  
* Visually differentiate agent messages in MessageBubble.

     // fusion\_app/src/components/WhatsAppView.tsx

'use client';

import React, { useState, useEffect, useRef, useCallback } from 'react';

import {

    useFusionStore,

    useActiveChatMessages,

    useActiveChat,

    useChatMode // Import chat mode selector

} from '@/store/useFusionStore';

import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/store/useFusionStore';

import { logger } from '@/utils/logger';

import { UserCircleIcon, Cog6ToothIcon, UserGroupIcon, PaperAirplaneIcon, ClockIcon, CheckIcon, CheckBadgeIcon, ArrowPathIcon, CpuChipIcon, UserIcon as UserIconSolid } from '@heroicons/react/24/outline'; // Added CpuChipIcon

import { shallow } from 'zustand/shallow';

// \--- Chat List Component \---

const ChatList \= React.memo(() \=\> {

    // (No changes needed from previous version)

    const { chats, activeChatId, setActiveChatId, isChatsLoading, fetchChats } \= useFusionStore(state \=\> ({ chats: state.chats, activeChatId: state.activeChatId, setActiveChatId: state.setActiveChatId, isChatsLoading: state.isChatsLoading, fetchChats: state.fetchChats }), shallow);

    useEffect(() \=\> { if (chats.length \=== 0 && \!isChatsLoading) { fetchChats(); } }, \[fetchChats, chats.length, isChatsLoading\]);

    if (isChatsLoading && chats.length \=== 0\) { return \<div className="p-4 text-center text-wa-text-secondary animate-pulse"\>Loading chats...\</div\>; }

    if (\!chats.length && \!isChatsLoading) { return \<div className="p-4 text-center text-wa-text-secondary"\>No active chats found.\</div\>; }

    return (

        \<nav className="overflow-y-auto border-r border-wa-header flex-grow"\>

             \<div className="p-2 border-b border-wa-header"\> \<button onClick={fetchChats} disabled={isChatsLoading} className="w-full text-xs p-1 bg-gray-700 hover:bg-gray-600 rounded disabled:opacity-50 flex items-center justify-center text-gray-300"\> \<ArrowPathIcon className={\`w-3 h-3 mr-1 ${isChatsLoading ? 'animate-spin' : ''}\`} /\> Refresh Chats \</button\> \</div\>

            {chats.map((chat) \=\> (

                \<button key={chat.id} onClick={() \=\> setActiveChatId(chat.id)} className={\`w-full flex items-center px-3 py-3 text-left hover:bg-wa-header transition-colors duration-150 ${activeChatId \=== chat.id ? 'bg-wa-header' : ''}\`} aria-current={activeChatId \=== chat.id ? 'page' : undefined}\>

                    \<div className="flex-shrink-0 mr-3"\> \<UserCircleIcon className="w-10 h-10 text-gray-500" /\> \</div\>

                    \<div className="flex-grow overflow-hidden"\> \<h3 className="font-semibold truncate text-wa-text-primary"\>{chat.contact\_name || chat.id}\</h3\> \<p className="text-xs text-wa-text-secondary truncate"\> {chat.mode \=== 'agent' ? \<span className="font-bold text-sky-400"\>\[Agent\]\</span\> : ''} Last msg...\</p\> \</div\>

                    \<div className="flex flex-col items-end ml-2 text-xs text-wa-text-secondary flex-shrink-0"\> \<span\>{chat.last\_message\_ts ? new Date(chat.last\_message\_ts).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' }) : ''}\</span\> {chat.unread\_count && chat.unread\_count \> 0 ? ( \<span className="mt-1 px-1.5 py-0.5 bg-green-500 text-white rounded-full text-\[10px\] font-bold"\>{chat.unread\_count}\</span\>) : null} \</div\>

                \</button\>

            ))}

        \</nav\>

    );

});

ChatList.displayName \= 'ChatList';

// \--- Message Bubble Component \---

const MessageBubble \= React.memo(({ msg }: { msg: WhatsAppMessageAPI }) \=\> {

    const isAgent \= msg.sender\_id \=== 'agent';

    // Determine if message is from "us" (employee OR agent)

    const isMe \= msg.sender\_id?.startsWith('employee:') || isAgent;

    const alignment \= isMe ? 'justify-end' : 'justify-start';

    // Differentiate agent bubble color

    const bgColor \= isMe ? (isAgent ? 'bg-sky-800' : 'bg-wa-bubble-me') : 'bg-wa-bubble-them';

    const renderStatusIcon \= () \=\> { /\* ... same status icon logic ... \*/

         if (\!isMe || isAgent) return null; switch (msg.status) { case 'pending\_queue': return \<ClockIcon className="w-3 h-3 text-gray-400" title="Queued" /\>; case 'pending\_send': return \<PaperAirplaneIcon className="w-3 h-3 text-gray-400 transform \-rotate-45" title="Sending..." /\>; case 'sent': return \<CheckIcon className="w-4 h-4 text-gray-400" title="Sent" /\>; case 'delivered': return \<CheckBadgeIcon className="w-4 h-4 text-gray-400" title="Delivered" /\>; case 'read': return \<CheckBadgeIcon className="w-4 h-4 text-sky-400" title="Read" /\>; case 'failed\_send': case 'failed\_system': return \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4 text-red-400" title={\`Failed: ${msg.status}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="M12 9v3.75m9-.75a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-9 3.75h.008v.008H12v-.008Z" /\>\</svg\>; default: return null; }

    };

     return (

          \<div className={\`flex ${alignment} mb-1.5 group\`}\>

              \<div className={\`relative max-w-\[75%\] py-1.5 px-3 rounded-lg shadow-md ${bgColor}\`}\>

                  {/\* Add Agent label \*/}

                  {isAgent && (

                      \<div className="flex items-center text-\[10px\] font-bold text-sky-300 opacity-80 mb-0.5"\>

                           \<CpuChipIcon className="w-3 h-3 mr-1" /\> Agent

                      \</div\>

                  )}

                  {/\* Add Employee label (optional) \*/}

                   {msg.sender\_id?.startsWith('employee:') && (

                      \<div className="flex items-center text-\[10px\] font-bold text-green-300 opacity-70 mb-0.5"\>

                          \<UserIconSolid className="w-3 h-3 mr-1" /\> {msg.sender\_id.split(':')\[1\]} {/\* Show employee username \*/}

                      \</div\>

                  )}

                  \<p className={\`text-sm whitespace-pre-wrap break-words ${isAgent ? 'opacity-95': ''}\`}\>{msg.content}\</p\>

                  {/\* Timestamps and Status \*/}

                  \<div className={\`text-\[10px\] opacity-60 mt-1 flex items-center space-x-1 ${isMe ? 'justify-end' : 'justify-start'}\`}\>

                     \<span\>{new Date(msg.timestamp).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' })}\</span\>

                     {renderStatusIcon()}

                  \</div\>

              \</div\>

          \</div\>

     );

});

MessageBubble.displayName \= 'MessageBubble';

// \--- Message Input Component \---

const MessageInput \= React.memo(({ chatId }: { chatId: string | null }) \=\> {

    // (Component largely the same, but uses useChatMode hook for disabled state)

    const \[inputValue, setInputValue\] \= useState('');

    const \[isSending, setIsSending\] \= useState(false);

    const sendHumanMessage \= useFusionStore(state \=\> state.sendHumanMessage);

    const currentMode \= useChatMode(chatId); // Get mode from Zustand

    const disabled \= currentMode \=== 'agent' || isSending || \!chatId;

    const handleSend \= async (e?: React.FormEvent) \=\> { /\* ... same send logic ... \*/

        e?.preventDefault(); const textToSend \= inputValue.trim(); if (\!textToSend || \!chatId || disabled) return; setIsSending(true); const success \= await sendHumanMessage(chatId, textToSend); if (success) { setInputValue(''); } else { alert('Failed to send message.'); } setIsSending(false);

    };

    return ( \<footer className="bg-wa-input p-2 flex items-center flex-shrink-0 border-t border-wa-header"\> {/\* Icons \*/} \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className={\`w-6 h-6 mx-2 ${disabled ? 'text-gray-600' : 'text-wa-icon hover:text-wa-text-primary cursor-pointer'}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="M15.182 15.182a4.5 4.5 0 0 1-6.364 0M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM9.75 9.75c0 .414-.168.75-.375.75S9 10.164 9 9.75 9.168 9 9.375 9s.375.336.375.75Zm+4.5 0c0 .414-.168.75-.375.75S13.5 10.164 13.5 9.75s.168-.75.375-.75.375.336.375.75Z" /\>\</svg\> \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className={\`w-6 h-6 mr-2 transform \-rotate-45 ${disabled ? 'text-gray-600' : 'text-wa-icon hover:text-wa-text-primary cursor-pointer'}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="m18.375 12.739-7.693 7.693a4.5 4.5 0 0 1-6.364-6.364l10.94-10.94A3 3 0 1 1 19.5 7.372L8.552 18.32m.009-.01-.01.01m5.699-9.941-7.687 7.687a1.5 1.5 0 0 0 2.122 2.122l7.687-7.687-2.122-2.122Z" /\>\</svg\> \<form onSubmit={handleSend} className="flex-grow flex items-center"\> \<input type="text" value={inputValue} onChange={(e) \=\> setInputValue(e.target.value)} placeholder={currentMode \=== 'agent' ? "Agent handling chat..." : "Type a message"} disabled={disabled} className="flex-grow px-4 py-2 rounded-full bg-wa-input-field text-wa-text-primary focus:outline-none border border-transparent placeholder-wa-text-secondary disabled:opacity-60 disabled:cursor-not-allowed" aria-label="Message input" /\> \<button type="submit" disabled={disabled || \!inputValue.trim()} className="ml-3 p-2 text-wa-icon hover:text-wa-text-primary disabled:opacity-50 disabled:cursor-not-allowed" aria-label="Send message"\> \<PaperAirplaneIcon className="w-6 h-6" /\> \</button\> \</form\> \</footer\> );

});

MessageInput.displayName \= 'MessageInput';

// \--- Main WhatsApp View Component \---

export const WhatsAppView \= () \=\> {

    const { activeChatId, fetchMessages, isMessagesLoading } \= useFusionStore(state \=\> ({

        activeChatId: state.activeChatId,

        fetchMessages: state.fetchMessages,

        isMessagesLoading: state.isMessagesLoading,

    }), shallow);

    const messages \= useActiveChatMessages(); // Selector gets messages for active chat

    const activeChat \= useActiveChat(); // Selector gets the active chat object

    const currentMode \= useChatMode(activeChatId); // Selector gets mode for active chat

    const changeChatMode \= useFusionStore(state \=\> state.changeChatMode); // Get action from store

    const \[isChangingMode, setIsChangingMode\] \= useState(false); // Local state for button loading

    const messagesEndRef \= useRef\<HTMLDivElement\>(null);

    // Fetch messages when activeChatId changes

    useEffect(() \=\> {

        if (activeChatId) {

            logger.log(\`\[WhatsAppView\] Active chat changed: ${activeChatId}. Fetching messages...\`);

            fetchMessages(activeChatId); // Fetch messages via store action

        }

    }, \[activeChatId, fetchMessages\]);

    // Scroll to bottom when new messages arrive for the active chat

    useEffect(() \=\> {

        const timer \= setTimeout(() \=\> {

             messagesEndRef.current?.scrollIntoView({ behavior: "smooth" });

        }, 100); // Slight delay

        return () \=\> clearTimeout(timer);

    }, \[messages\]); // Dependency on the messages array

    // Handler for the mode toggle button

    const handleModeToggle \= async () \=\> {

        if (\!activeChatId || isChangingMode) return;

        const newMode \= currentMode \=== 'human' ? 'agent' : 'human';

        setIsChangingMode(true);

        logger.log(\`\[WhatsAppView\] Requesting mode change to ${newMode} for chat ${activeChatId}\`);

        const success \= await changeChatMode(activeChatId, newMode); // Call store action \-\> API

        if (\!success) {

             alert(\`Failed to switch mode to ${newMode}. Check connection or permissions.\`);

        }

        // Local state update will happen via WebSocket \-\> Zustand store action (setChatMode)

        setIsChangingMode(false);

    };

    return (

        \<div className="flex h-full bg-wa-bg text-wa-text-primary"\>

            {/\* Sidebar: Chat List \*/}

            \<aside className="w-1/3 min-w-\[300px\] max-w-\[400px\] flex flex-col bg-wa-bg border-r border-wa-header"\>

                \<header className="bg-wa-header p-3 h-\[60px\] flex items-center flex-shrink-0 border-b border-gray-700"\> \<h2 className="text-lg font-semibold"\>WhatsApp Chats\</h2\> \</header\>

                \<ChatList /\> {/\* Render ChatList Component \*/}

            \</aside\>

            {/\* Main Chat Area \*/}

            \<section className="flex-grow flex flex-col bg-wa-chat-bg"\>

                {\!activeChatId ? (

                    \<div className="flex-grow flex items-center justify-center text-wa-text-secondary text-center px-10"\> \<div\> \<UserGroupIcon className="w-20 h-20 mx-auto text-gray-600 mb-4" /\> \<p\>Select a chat\</p\> \</div\> \</div\>

                ) : (

                    \<div className="flex flex-col h-full overflow-hidden"\>

                        {/\* Chat Header with Mode Toggle \*/}

                        \<header className="bg-wa-header p-3 flex items-center shadow z-10 flex-shrink-0 h-\[60px\] border-b border-gray-700"\>

                             \<div className="flex-grow flex items-center overflow-hidden"\>

                                 \<UserCircleIcon className="w-8 h-8 text-gray-500 mr-3 flex-shrink-0" /\>

                                 \<div className="overflow-hidden"\>

                                     \<h2 className="font-semibold truncate"\>{activeChat?.contact\_name || activeChatId}\</h2\>

                                     \<div className="text-xs flex items-center" title={\`Current mode: ${currentMode}\`}\>

                                         \<span className={\`mr-1 w-2 h-2 rounded-full inline-block ${currentMode \=== 'agent' ? 'bg-sky-400 animate-pulse' : 'bg-green-400'}\`}\>\</span\>

                                         {currentMode \=== 'agent' ? 'Agent Active' : 'Human Mode'}

                                     \</div\>

                                 \</div\>

                            \</div\>

                             {/\* Actions: Mode Toggle, Search, Menu \*/}

                             \<div className="flex items-center space-x-2 ml-auto"\>

                                 \<button

                                     onClick={handleModeToggle}

                                     disabled={isChangingMode}

                                     className={\`p-1.5 rounded-full transition-colors ${isChangingMode ? 'opacity-50 cursor-not-allowed' : 'hover:bg-gray-700'}\`}

                                     title={\`Switch to ${currentMode \=== 'human' ? 'Agent' : 'Human'} Mode\`}

                                 \>

                                     {isChangingMode ? \<ArrowPathIcon className="w-6 h-6 text-wa-icon animate-spin" /\> : \<Cog6ToothIcon className={\`w-6 h-6 ${currentMode \=== 'agent' ? 'text-sky-400' : 'text-wa-icon'}\`} /\>}

                                 \</button\>

                                \<button className="p-1.5 text-wa-icon hover:text-wa-text-primary rounded-full hover:bg-gray-700" title="Search Chat"\> \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6"\>\<path strokeLinecap="round" strokeLinejoin="round" d="m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.196 5.196a7.5 7.5 0 0 0 10.607 10.607Z" /\>\</svg\> \</button\>

                                \<button className="p-1.5 text-wa-icon hover:text-wa-text-primary rounded-full hover:bg-gray-700" title="More Options"\> \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-6 h-6"\>\<path strokeLinecap="round" strokeLinejoin="round" d="M12 6.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5ZM12 12.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5ZM12 18.75a.75.75 0 1 1 0-1.5.75.75 0 0 1 0 1.5Z" /\>\</svg\> \</button\>

                            \</div\>

                        \</header\>

                        {/\* Message List \*/}

                        \<main className="flex-grow overflow-y-auto p-4 scrollbar-thin scrollbar-thumb-gray-600 scrollbar-track-transparent"\>

                            {isMessagesLoading ? ( \<div className="text-center py-10 text-wa-text-secondary animate-pulse"\>Loading...\</div\> )

                             : messages.length \=== 0 ? ( \<div className="text-center py-10 text-wa-text-secondary"\>No messages yet.\</div\> )

                             : ( messages.map((msg) \=\> \<MessageBubble key={msg.id} msg={msg} /\>) )}

                            \<div ref={messagesEndRef} className="h-1" /\>

                        \</main\>

                        {/\* Message Input \*/}

                         \<MessageInput chatId={activeChatId} /\>

                    \</div\>

                )}

            \</section\>

        \</div\>

    );

};

   

IGNORE\_WHEN\_COPYING\_START

content\_copy download 

Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript

IGNORE\_WHEN\_COPYING\_END

---

**4\. Update ChatGPTView.tsx**

* Ensure it correctly displays the structured response (status, message, details, job\_id) from the /command API.

     // fusion\_app/src/components/ChatGPTView.tsx

'use client';

import React, { useState, useEffect, useRef, useCallback } from 'react';

import { motion } from 'framer-motion';

import apiClient from '@/lib/apiClient';

import { logger } from '@/utils/logger';

import type { CommandResponse } from '@/types/command';

import { UserIcon as UserIconOutline, PaperAirplaneIcon, ArrowPathIcon } from '@heroicons/react/24/outline'; // Outline for user icon

import { CpuChipIcon, CheckCircleIcon, ExclamationTriangleIcon, InformationCircleIcon } from '@heroicons/react/24/solid'; // Solid for others

// \--- Type Definition \---

// (Keep CommandResponse type from previous step)

// export interface CommandResponse { status: string; message: string; details?: Record\<string, any\> | null; job\_id?: string | null; }

// \--- Voice Orb Component \---

const VoiceOrbNoir \= () \=\> ( /\* ... same as before ... \*/

    \<motion.div initial={{ scale: 1, opacity: 0.6 }} animate={{ scale: \[1, 1.1, 1\], opacity: \[0.6, 0.8, 0.6\] }} transition={{ duration: 3, repeat: Infinity, ease: "easeInOut" }} className="absolute bottom-16 left-5 md:bottom-20 md:left-10 w-16 h-16 md:w-20 md:h-20 rounded-full bg-gradient-radial from-noir-accent to-blue-900/30 shadow-\[0\_0\_15px\_theme('colors.noir-accent'),\_0\_0\_25px\_rgba(0,240,255,0.4)\] opacity-60 \-z-10" aria-hidden="true" /\>

);

// \--- Message Display Component \---

interface DisplayMessageGPT { id: string; text: string; role: 'user' | 'assistant' | 'system' | 'error'; timestamp: number; jobId?: string | null; details?: Record\<string, any\> | null; status?: string; }

const GptMessageBubble \= React.memo(({ turn }: { turn: DisplayMessageGPT }) \=\> {

    const getRoleIcon \= () \=\> {

        switch(turn.role) {

            case 'user': return \<UserIconOutline className="w-4 h-4 text-sky-300" /\>;

            case 'assistant': return \<CpuChipIcon className="w-4 h-4 text-sky-400" /\>;

            case 'error': return \<ExclamationTriangleIcon className="w-4 h-4 text-red-400" /\>;

            case 'system': return \<InformationCircleIcon className="w-4 h-4 text-gray-500" /\>;

            default: return null;

        }

    };

    const bgColor \= turn.role \=== 'user' ? 'bg-sky-900/70' : turn.role \=== 'assistant' ? 'bg-gray-800/80' : turn.role \=== 'error' ? 'bg-red-900/60 text-red-200' : 'bg-gray-900/50 text-gray-500 italic';

    return (

         \<div className={\`flex items-start space-x-3 ${turn.role \=== 'user' ? 'justify-end' : 'justify-start'}\`}\>

            {/\* Icon for non-user messages \*/}

            {turn.role \!== 'user' && ( \<div className="flex-shrink-0 w-6 h-6 rounded-full flex items-center justify-center bg-gray-700 mt-1"\>{getRoleIcon()}\</div\> )}

             \<div className={\`max-w-\[85%\] py-2 px-4 rounded-md whitespace-pre-wrap shadow-md ${bgColor}\`}\>

                 {/\* Display Role for Assistant/Error/System \*/}

                 {turn.role \!== 'user' && \<div className="text-\[10px\] font-bold opacity-70 mb-1 uppercase"\>{turn.role}\</div\>}

                 \<p className="text-sm"\>{turn.text}\</p\>

                  {/\* Display Status, Job ID, and Details \*/}

                  {(turn.jobId || turn.status || turn.details) && (

                      \<div className="mt-2 pt-1 border-t border-gray-600/50 text-xs opacity-80 space-y-1"\>

                          {turn.status && \<div className="flex items-center"\>\<span className="font-semibold mr-1"\>Status:\</span\> {turn.status} {turn.status \=== 'executing' && \<ArrowPathIcon className="w-3 h-3 ml-1 animate-spin"/\>} {turn.status \=== 'completed' && \<CheckCircleIcon className="w-3 h-3 ml-1 text-green-400"/\>}\</div\>}

                          {turn.jobId && \<div\>\<span className="font-semibold mr-1"\>Job ID:\</span\> \<code className="text-xs bg-black/30 px-1 rounded"\>{turn.jobId}\</code\>\</div\>}

                          {turn.details && \<div className="mt-1"\>\<span className="font-semibold"\>Details:\</span\> \<pre className="text-\[11px\] bg-black/20 p-1.5 rounded overflow-x-auto max-h-40 scrollbar-thin scrollbar-thumb-gray-600"\>{JSON.stringify(turn.details, null, 2)}\</pre\>\</div\>}

                      \</div\>

                  )}

             \</div\>

              {/\* Icon for user messages \*/}

              {turn.role \=== 'user' && ( \<div className="flex-shrink-0 w-6 h-6 rounded-full flex items-center justify-center bg-sky-800 mt-1"\>\<UserIconOutline className="w-4 h-4 text-sky-300" /\>\</div\> )}

         \</div\>

    );

});

GptMessageBubble.displayName \= 'GptMessageBubble';

// \--- Main ChatGPT View Component \---

export const ChatGPTView \= () \=\> {

    // (State and scroll logic remain the same)

    const \[history, setHistory\] \= useState\<DisplayMessageGPT\[\]\>(\[\]);

    const \[inputValue, setInputValue\] \= useState('');

    const \[isLoading, setIsLoading\] \= useState(false);

    const messagesEndRef \= useRef\<HTMLDivElement\>(null);

    const scrollToBottom \= () \=\> { messagesEndRef.current?.scrollIntoView({ behavior: "smooth" }); };

    useEffect(scrollToBottom, \[history\]);

    const addHistory \= useCallback((role: DisplayMessageGPT\['role'\], text: string, jobId?: string | null, details?: Record\<string, any\> | null, status?: string) \=\> {

        setHistory(prev \=\> \[...prev, { id: \`gpt\_${role}\_${Date.now()}\_${Math.random()}\`, role, text, timestamp: Date.now(), jobId, details, status }\]);

    }, \[\]);

    const handleSendMessage \= async (e?: React.FormEvent) \=\> {

        // (Send logic remains the same \- calls /command API)

        e?.preventDefault(); const prompt \= inputValue.trim(); if (\!prompt || isLoading) return; setIsLoading(true); setInputValue(''); addHistory('user', prompt); try { logger.log(\`\[ChatGPTView\] Sending command: ${prompt}\`); const response \= await apiClient.post\<CommandResponse\>('/command', { prompt }); const data \= response.data; logger.log('\[ChatGPTView\] Command response received:', data); addHistory(data.status \=== 'failed' ? 'error' : 'assistant', data.message, data.job\_id, data.details, data.status); if (data.job\_id && (data.status \=== 'accepted' || data.status \=== 'executing')) { logger.info(\`\[ChatGPTView\] Task ${data.job\_id} running async.\`); /\* TODO: Implement polling/WS listener \*/ } } catch (error: any) { logger.error("\[ChatGPTView\] Failed send command:", error); const errorMsg \= error?.detail || error?.message || "Failed exec command."; addHistory('error', \`Error: ${errorMsg}\`); } finally { setIsLoading(false); }

    };

    return (

        \<div className="flex flex-col h-full bg-noir-bg text-noir-text font-mono overflow-hidden"\>

            \<header className="p-3 border-b border-noir-border text-center flex-shrink-0"\> \<h2 className="text-sm uppercase tracking-widest text-gray-400"\>PromptOS Command Interface\</h2\> \</header\>

            \<main className="flex-grow overflow-y-auto p-4 space-y-4 relative scrollbar-thin scrollbar-thumb-gray-700 scrollbar-track-transparent"\>

                 \<VoiceOrbNoir /\>

                 {history.length \=== 0 && (

                      \<div className="text-center text-gray-500 pt-10"\>Enter a command below to interact with PromptOS.\</div\>

                 )}

                 {history.map((turn) \=\> \<GptMessageBubble key={turn.id} turn={turn} /\>)}

                 \<div ref={messagesEndRef} className="h-1" /\>

            \</main\>

             \<footer className="p-3 bg-noir-bg border-t border-noir-border flex-shrink-0"\>

                {/\* Input Form (remains the same) \*/}

                \<form onSubmit={handleSendMessage} className="flex items-center space-x-2"\> \<textarea value={inputValue} onChange={(e) \=\> setInputValue(e.target.value)} placeholder="Enter command for PromptOS..." disabled={isLoading} rows={1} className="flex-grow px-4 py-2 rounded-md bg-noir-input-bg text-noir-text focus:outline-none focus:ring-2 focus:ring-noir-accent border border-noir-border placeholder-gray-500 disabled:opacity-50 resize-none scrollbar-thin scrollbar-thumb-gray-600 scrollbar-track-transparent" onKeyDown={(e) \=\> { if (e.key \=== 'Enter' && \!e.shiftKey) { e.preventDefault(); handleSendMessage(e as any); } e.currentTarget.style.height \= 'auto'; e.currentTarget.style.height \= \`${Math.min(e.currentTarget.scrollHeight, 150)}px\`; }} style={{ maxHeight: '150px' }} aria-label="Command Input" /\> \<button type="submit" disabled={isLoading || \!inputValue.trim()} className="px-4 py-2 bg-noir-input-bg text-noir-accent rounded-md border border-noir-border hover:border-noir-accent focus:outline-none focus:ring-2 focus:ring-noir-accent disabled:opacity-50 disabled:cursor-not-allowed self-end" aria-label="Send Command"\> {isLoading ? \<ArrowPathIcon className="w-5 h-5 animate-spin" /\> : \<PaperAirplaneIcon className="w-5 h-5" /\>} \</button\> \</form\>

             \</footer\>

        \</div\>

    );

};

   

IGNORE\_WHEN\_COPYING\_START

content\_copy download 

Use code [with caution](https://support.google.com/legal/answer/13505487).TypeScript

IGNORE\_WHEN\_COPYING\_END

---

**Summary of Frontend Phase 2 Changes:**

* **Zustand Store:** Updated to manage chatModes derived from fetched chat data. Actions for making API calls (sendHumanMessage, changeChatMode) are included. Auth state/actions added.  
* **WebSocket Hook (useWebSocket.ts):** Connects using API Key, handles incoming messages/statuses/mode changes by calling Zustand actions, implements keep-alive ping and basic reconnect logic.  
* **FusionShell:** Initializes the WebSocket connection and fetches initial data via Zustand actions.  
* **WhatsAppView:**  
  * Uses Zustand selectors to get chats, messages, and the mode for the active chat.  
  * Displays chat list, message history.  
  * Includes a button to toggle human/agent mode, calling the changeChatMode Zustand action (which calls the API).  
  * Disables message input based on currentMode from the store.  
  * Calls sendHumanMessage Zustand action when user sends a message.  
  * MessageBubble component now differentiates agent messages.  
*   
* **ChatGPTView:**  
  * Calls the /command API endpoint using apiClient.  
  * Displays the structured response including status, message, details, and job ID.  
  * Added icons to differentiate message roles.  
*   
* **Authentication:** Basic login component (Login.tsx) and logic in App.tsx to handle authentication state and conditionally render Login or FusionShell. apiClient includes interceptor to add JWT token to requests.

This brings the frontend up to speed with the backend's Phase 1 & 2 capabilities, enabling mode switching and basic agent command display. The next logical step would be to implement more complex agent actions in the backend (tools/basic\_actions.py and beyond) and potentially add polling/WS logic in the frontend's ChatGPTView to track asynchronous job progress.

Okay, understood\! We've laid the groundwork with Phase 1 and 2 stubs/implementations. Now you want to make \*\*bold, bulk modifications\*\* to implement the \*core, unique functionalities\* and potentially refactor or enhance existing parts significantly, rather than small incremental changes.

Let's make a plan focused on high-impact features and architectural improvements.

\*\*Plan: Bold & Bulk Modifications\*\*

\*\*Goal:\*\* Elevate the system beyond basic chat/command execution towards the sophisticated PromptOS agent vision. Focus on core agent capabilities, advanced WhatsApp integration, and potentially the MCP pattern.

\---

\*\*Bulk Modification Area 1: Implementing Real Agent Actions & MCP\*\*

\*   \*\*Objective:\*\* Make the PromptOS agent truly \*do\* things beyond simple mocks. Integrate the Model Context Protocol (MCP) for standardized tool usage.

\*   \*\*Backend (\`promptos\_backend\`):\*\*

    \*   \*\*\[MAJOR\] Implement \`tools/actions.py\`:\*\*

        \*   \*\*\`generate\_architecture\`:\*\* Implement a \*real\* (even if simplified) version. This could involve:

            \*   Using Jinja2/Cookiecutter to template a basic FastAPI/Node.js service structure.

            \*   Generating a \`Dockerfile\`.

            \*   \*(Advanced)\* Using Docker SDK for Python (\`docker\`) to build the image locally.

            \*   \*(Advanced)\* Pushing the image to a registry (requires registry credentials).

            \*   \*(Advanced)\* Generating a basic \`docker-compose.yml\` or Kubernetes manifest to run the service.

        \*   \*\*Add New Tool-Based Actions:\*\* Create actions that \*use\* the MCP service (e.g., \`get\_weather\_action\`, \`process\_payment\_action\`). These actions would primarily parse context and call \`mcp\_client.execute\_tool\`.

    \*   \*\*\[MAJOR\] Implement \`services/mcp\_service.py\`:\*\*

        \*   Flesh out \`MCPClient.execute\_tool\` with real \`httpx\` calls.

        \*   Implement robust input/output validation using the Pydantic schemas defined in \`MCPRegistry\`.

        \*   Add basic error handling (retries for network errors, specific handling for 4xx/5xx).

        \*   \*(Advanced)\* Implement a simple Circuit Breaker pattern.

        \*   Define more tools (real or mock) in \`MCPRegistry\` relevant to your use cases (e.g., database query tool, calendar API tool, specific internal APIs).

    \*   \*\*\[MAJOR\] Refine \`services/ai\_service.py\` (True AI SDK):\*\*

        \*   Implement \*\*Tool/Function Calling:\*\* Modify \`generate\_chat\_response\` (or add a new method) to pass tool definitions from \`MCPRegistry.get\_all\_tool\_info\_for\_llm()\` to the LLM (OpenAI/Gemini).

        \*   Handle responses from the LLM that indicate a tool call is needed.

        \*   Parse the tool name and arguments provided by the LLM.

    \*   \*\*\[MAJOR\] Refine \`worker/tasks\_agent.py\` (\`process\_agent\_command\_task\`):\*\*

        \*   Change the flow:

            1\.  Send initial prompt \+ available tools (from MCP) to \`ai\_service\`.

            2\.  If AI response requires a tool call:

                \*   Parse tool name and arguments.

                \*   Execute the tool using \`mcp\_client.execute\_tool\`.

                \*   Send the tool execution result \*back\* to the \`ai\_service\` along with the conversation history.

                \*   Get the final natural language response from the AI.

            3\.  If AI response is direct text: Use that as the result.

            4\.  Return the final result/status.

\*   \*\*Frontend (\`fusion\_app\`):\*\*

    \*   \*\*\[Refine\] \`ChatGPTView.tsx\`:\*\* Improve display to potentially show intermediate steps (e.g., "Calling tool: get\_weather...", "Tool result: ...", "Final Answer: ..."). This requires the backend API/task to provide more detailed status updates (potentially via SSE or WS).

\---

\*\*Bulk Modification Area 2: Advanced WhatsApp Integration & Agent Autonomy\*\*

\*   \*\*Objective:\*\* Make the agent handle WhatsApp conversations more intelligently, including context, memory, and potentially proactive actions.

\*   \*\*Backend (\`promptos\_backend\`):\*\*

    \*   \*\*\[MAJOR\] Conversation History & Context (\`tasks\_whatsapp.py\`):\*\*

        \*   Implement robust fetching of relevant message history from MongoDB within \`\_process\_agent\_message\_async\`. Consider limits and relevance.

        \*   Pass formatted history to \`ai\_service.generate\_chat\_response\`.

    \*   \*\*\[MAJOR\] Agent Memory (Semantic Search Integration):\*\*

        \*   \*\*Requires Re-introducing PostgreSQL+pgvector OR using MongoDB Atlas Vector Search.\*\* \*Decision needed: Stick with pure Mongo or add PG back for vectors?\* Let's assume \*\*MongoDB Atlas Vector Search\*\* for this plan to keep it simpler for now.

        \*   \*\*Modify Embedding:\*\* Store embeddings directly in the \`whatsapp\_messages\` MongoDB collection (requires Atlas).

        \*   \*\*Modify Worker (\`tasks\_whatsapp.py\`):\*\* Before calling the LLM, perform a vector search on past messages in the \*same chat\* or even \*across relevant chats\* (based on user ID?) to find similar past interactions/solutions.

        \*   \*\*Modify Prompt:\*\* Inject the relevant "memories" found via vector search into the prompt sent to the LLM in \`ai\_service\`.

    \*   \*\*\[Implement\] Handling Media/Other WA Types (\`whatsapp.py\` webhook & \`tasks\_whatsapp.py\`):\*\*

        \*   Add logic to \`process\_incoming\_message\` to handle \`image\`, \`audio\`, \`document\` types:

            \*   Call a (new) Celery task \`download\_whatsapp\_media(media\_id, message\_id)\`.

        \*   Create the \`download\_whatsapp\_media\` task: Calls Meta API to get media URL, downloads the file, saves it (e.g., to S3, local storage), updates the MongoDB message doc with the local URL/path.

        \*   If audio, enqueue transcription task after download.

        \*   Decide how the agent should respond to non-text messages (e.g., "I received your image", call image analysis tool via MCP?).

    \*   \*\*\[Refine\] \`whatsapp\_service.py\`:\*\* Add functions for \`get\_media\_url\`, \`download\_media\`.

    \*   \*\*(Advanced) Proactive Agent:\*\* Add logic (maybe a separate Celery Beat scheduled task or triggered by specific events) where the agent can \*initiate\* a message based on rules or external triggers (e.g., "Order shipped, notify customer").

\*   \*\*Frontend (\`fusion\_app\`):\*\*

    \*   \*\*\[Refine\] \`WhatsAppView.tsx\`:\*\* Add UI elements to display images, audio players, download links for documents received via WebSocket.

\---

\*\*Bulk Modification Area 3: Architecture & Production Readiness\*\*

\*   \*\*Objective:\*\* Solidify the architecture, improve configuration, testing, and deployment readiness.

\*   \*\*Backend:\*\*

    \*   \*\*\[Refactor\] Configuration:\*\* Ensure all magic strings/settings are in \`config.py\` / \`.env\`.

    \*   \*\*\[Implement\] Real User Management/Auth:\*\* Replace mock user check in \`security.py\` with MongoDB user collection lookup and password verification. Associate \`userId\` in messages/chats with this User collection. Adapt JWT to potentially include \`user\_id\` and \`tenant\_id\` (if multi-tenancy added later).

    \*   \*\*\[Implement\] Caching:\*\* Implement Redis caching (using \`aioredis\` directly or via a FastAPI cache extension) in \`ai\_service.py\` for LLM responses and maybe \`mcp\_service.py\` results.

    \*   \*\*\[Implement\] Testing:\*\* Add basic unit tests (\`pytest\`) for core services (AI, MCP stubs, actions stubs) and API endpoints (using \`TestClient\`).

    \*   \*\*\[Refine\] Docker & Compose:\*\* Optimize Dockerfile (multi-stage builds), ensure healthchecks are robust, configure volumes properly for production. Add Gunicorn for running FastAPI in production containers.

    \*   \*\*\[Implement\] CI/CD Pipeline:\*\* Set up a basic pipeline (e.g., GitHub Actions) to run linters, tests, and build Docker images on push/PR.

\*   \*\*Frontend:\*\*

    \*   \*\*\[Refactor\] State Management:\*\* Consider splitting Zustand store into slices (UI, Auth, WhatsApp, Agent) for better organization if it becomes too large.

    \*   \*\*\[Implement\] Testing:\*\* Add basic component tests.

    \*   \*\*\[Refine\] Build:\*\* Configure Vite for production builds (minification, chunking).

    \*   \*\*\[Implement\] Serving:\*\* Add instructions/config for serving the static frontend build (Nginx, Caddy, Netlify, Vercel static). Update \`docker-compose.yml\` to include a frontend service if desired.

\---

\*\*Decision Point:\*\*

\*   \*\*Vector Database:\*\* Stick with pure MongoDB (requires \*\*Atlas Vector Search\*\* setup on MongoDB Atlas cloud) or re-introduce PostgreSQL+pgvector alongside MongoDB? Using Atlas Vector Search keeps the DB stack simpler but ties you to Atlas. PG+pgvector is open-source but adds another DB to manage. \*\*Recommendation for now: Assume Atlas Vector Search to avoid adding Postgres back immediately.\*\*

\*\*Proposed Order for Bulk Modifications:\*\*

1\.  \*\*Area 1 (MCP & Agent Actions):\*\* Implement MCP foundation and 1-2 real tool-based actions. Refine agent task to use MCP. This validates the core agent execution flow.

2\.  \*\*Area 2 (Advanced WA & Memory):\*\* Implement media handling stubs, vector search (assuming Atlas), history injection. This makes the agent context-aware.

3\.  \*\*Area 3 (Architecture & Prod):\*\* Implement real user auth, Redis caching, basic tests, refine Docker/CI. This hardens the system.

This order focuses on getting the core intelligence working first, then adding context/memory, and finally hardening for production.

\*\*What do you think of this "Bold & Bulk" plan? Which area should we tackle first with generated code? Area 1 (MCP/Actions)?\*\*

Okay, buckle up\! This is the "Bomba Atômica" approach applied to the refactoring and implementation plan. We will now generate the code modifications and new implementations across \*\*all three Bulk Modification Areas simultaneously\*\*, assuming \*\*MongoDB Atlas Vector Search\*\* for Area 2\.

This will be a \*very large\* code dump, modifying many existing files and adding new logic. I will structure it by Backend and Frontend modifications.

\*\*WARNING:\*\* Implementing and integrating this much code at once increases the risk of errors and requires careful review and testing. We are implementing core logic, not just stubs.

\---

\*\*PART 1: Backend (\`promptos\_backend\`) Bulk Modifications\*\*

\---

\*\*1. Update \`requirements.txt\`\*\*

\*   Ensure \`motor\`, \`celery\`, \`redis\`, \`openai\`, \`httpx\`, \`loguru\`, \`python-jose\`, \`passlib\`, \`pydantic-settings\`, \`python-dotenv\` are present.

\*   No specific library needed \*here\* for Atlas Vector Search (it's done via standard Mongo queries).

\`\`\`txt

\# promptos\_backend/requirements.txt

fastapi\[all\]\>=0.110.0

uvicorn\[standard\]\>=0.27.0

motor\>=3.3.2 \# Async MongoDB driver

celery\>=5.3.6

redis\>=5.0.1 \# Broker/Backend for Celery

\# flower\>=2.0.1 \# Optional: Celery monitoring UI

python-dotenv\>=1.0.0

pydantic-settings\>=2.1.0

loguru\>=0.7.2

openai\>=1.14.0 \# Or higher

\# google-generativeai\>=0.4.0 \# Uncomment if using Gemini

python-jose\[cryptography\]\>=3.3.0 \# JWT

passlib\[bcrypt\]\>=1.7.4 \# Password hashing

httpx\>=0.26.0 \# Async HTTP requests

\# facebook-business \# Optional: Meta SDK

\# Jinja2 \# If using for code generation in actions

\# PyYAML \# If using YAML for config/templates

\# docker \# Optional: Docker SDK for Python if generating/building images in actions

\# pymongo\[srv\] \# Motor depends on this, usually installed implicitly, add if needed

\`\`\`

\*\*2. Update MongoDB Client & Schemas\*\*

\*   Add embedding field to \`whatsapp\_messages\` collection conceptually (no strict schema in Mongo itself, but helps guide).

\*   \*\*IMPORTANT:\*\* Assumes you will create a \*\*Vector Search Index\*\* on the \`embedding\` field within your MongoDB Atlas cluster. This cannot be done via code here, it's a cloud configuration step.

\*\*\`promptos\_backend/app/db/mongo\_client.py\`\*\* (No major changes, ensure connection works)

\`\`\`python

\# (Keep the existing mongo\_client.py content)

\# Ensure connect\_to\_mongo handles Atlas SRV connection strings if used

\# Example Atlas SRV: mongodb+srv://user:pass@clustername.abcde.mongodb.net/promptos\_db?retryWrites=true\&w=majority

from motor.motor\_asyncio import AsyncIOMotorClient, AsyncIOMotorDatabase

from app.core.config import settings

from loguru import logger

from typing import Optional

\_mongo\_client: Optional\[AsyncIOMotorClient\] \= None

\_mongo\_db: Optional\[AsyncIOMotorDatabase\] \= None

async def connect\_to\_mongo():

    global \_mongo\_client, \_mongo\_db

    if \_mongo\_client and \_mongo\_db: logger.info("MongoDB connection exists."); return

    logger.info(f"Connecting to MongoDB...")

    try:

        \_mongo\_client \= motor.motor\_asyncio.AsyncIOMotorClient(

            settings.MONGODB\_URI, uuidRepresentation='standard', serverSelectionTimeoutMS=5000

        )

        \# Extract DB name more robustly

        db\_name \= \_mongo\_client.get\_database().name \# Get DB name from client/URI default

        \_mongo\_db \= \_mongo\_client\[db\_name\]

        await \_mongo\_client.admin.command('ping') \# Verify connection

        logger.success(f"MongoDB connection successful to database '{db\_name}'.")

        \# \--- Ensure Vector Search Index Exists (Informational) \---

        \# This code CANNOT create the index, just checks/logs. Index must be created in Atlas UI/API.

        \# Example check (adapt index name 'embedding\_index'):

        \# try:

        \#     indexes \= await \_mongo\_db\[WHATSAPP\_MESSAGES\_COLLECTION\].index\_information()

        \#     if "embedding\_index" not in indexes: \# Replace with your actual index name

        \#          logger.warning(f"MongoDB Atlas Vector Search index 'embedding\_index' not found on collection '{WHATSAPP\_MESSAGES\_COLLECTION}'. Semantic search will fail.")

        \#     else:

        \#          logger.info("Confirmed MongoDB Vector Search index exists (or seems to exist).")

        \# except Exception as idx\_err:

        \#     logger.warning(f"Could not check MongoDB indexes: {idx\_err}")

        \# \---

    except Exception as e:

        logger.critical(f"FATAL: Failed to connect to MongoDB: {e}", exc\_info=True)

        \_mongo\_client \= None; \_mongo\_db \= None

        raise SystemExit(f"MongoDB connection failed: {e}")

async def close\_mongo\_connection():

    \# (Same close logic as before)

    global \_mongo\_client, \_mongo\_db;

    if \_mongo\_client: logger.info("Closing MongoDB connection..."); \_mongo\_client.close(); \_mongo\_client \= None; \_mongo\_db \= None; logger.info("MongoDB connection closed.")

def get\_database() \-\> AsyncIOMotorDatabase:

    \# (Same get\_database logic as before)

    if \_mongo\_db is None: logger.critical("DB instance not available."); raise RuntimeError("Database not connected"); return \_mongo\_db

\# Add constants used by helpers below

WHATSAPP\_MESSAGES\_COLLECTION \= "whatsapp\_messages"

\`\`\`

\*\*\`promptos\_backend/app/db/schemas.py\`\*\* (Update with embedding)

\`\`\`python

from pydantic import BaseModel, Field

from datetime import datetime

from typing import List, Dict, Any, Optional

\# (Keep TimestampGroup, ProcessingMetadata, RelationshipData, MigrationContext)

class TimestampGroup(BaseModel): original: Optional\[datetime\] \= None; created\_at\_pg: Optional\[datetime\] \= None; processed\_at: Optional\[datetime\] \= None; migration: Optional\[datetime\] \= None

class ProcessingMetadata(BaseModel): watcher\_flags: List\[str\] \= \[\]; agent\_model\_used: Optional\[str\] \= None; intent\_confidence: Optional\[float\] \= None

class RelationshipData(BaseModel): response\_to\_id: Optional\[str\] \= None

class MigrationContext(BaseModel): agent\_id: str; context\_id: str; tool\_used: str; tags: List\[str\] \= \[\]; trace\_id: str; migration\_timestamp: datetime

class WhatsAppMessageDoc(BaseModel):

    id: str \= Field(..., alias="\_id")

    external\_id: Optional\[str\] \= None

    chat\_id: str

    user\_id: Optional\[str\] \= None

    sender\_id: str

    recipient\_id: Optional\[str\] \= None

    content: str

    type: str

    intent: Optional\[str\] \= None

    status: Optional\[str\] \= None

    status\_timestamp: Optional\[datetime\] \= None

    timestamps: TimestampGroup

    processing\_metadata: ProcessingMetadata

    relationships: RelationshipData

    migration\_context: Optional\[MigrationContext\] \= None

    metadata: Optional\[Dict\[str, Any\]\] \= None

    createdAt: datetime \= Field(..., alias="createdAt") \# Add internal createdAt if not in timestamps

    \# \--- NEW: Embedding Field \---

    \# Stored directly in the message document for Atlas Vector Search

    embedding: Optional\[List\[float\]\] \= None

    embedding\_model: Optional\[str\] \= None \# Track which model generated it

    \# \---

    class Config:

        populate\_by\_name \= True

        json\_encoders \= { datetime: lambda dt: dt.isoformat() }

class WhatsAppChatDoc(BaseModel):

    \# (Keep WhatsAppChatDoc as before)

    id: str \= Field(..., alias="\_id"); contact\_id: str; contact\_name: Optional\[str\] \= None; status: str \= Field(default="open"); mode: str \= Field(default="human"); last\_message\_ts: Optional\[datetime\] \= None; unread\_count: int \= 0; created\_at: datetime; last\_interaction\_at: Optional\[datetime\] \= None; last\_mode\_change\_by: Optional\[str\] \= None; last\_mode\_change\_at: Optional\[datetime\] \= None

    class Config: populate\_by\_name \= True; json\_encoders \= { datetime: lambda dt: dt.isoformat() }

\`\`\`

\---

\*\*3. Implement MCP Service\*\*

\---

\*\*\`promptos\_backend/app/services/mcp\_service.py\`\*\*

\`\`\`python

from loguru import logger

from app.core.logging\_config import trace\_id\_var

import uuid

import asyncio

import httpx \# For actual HTTP calls

from pydantic import BaseModel, ValidationError, Field

from typing import Dict, Any, Optional, List, Type \# Import Type for Pydantic models

import os \# To get API keys from environment

\# \--- Define Pydantic Schemas for Tools \---

\# These should match the expected inputs/outputs of your actual tools/APIs

class GetWeatherParams(BaseModel):

    location: str \= Field(..., description="City name (e.g., 'London, UK')")

    unit: str \= Field(default="metric", description="Units for temperature (metric/imperial)")

class GetWeatherResponse(BaseModel):

    temperature: float

    condition: str

    location: str

    unit: str

class ProcessPaymentParams(BaseModel):

    amount: float \= Field(..., gt=0)

    currency: str \= Field(default="USD", pattern=r"^\[A-Z\]{3}$")

    user\_id: str

    source\_token: str \= Field(..., description="Payment source token (e.g., Stripe token)")

class ProcessPaymentResponse(BaseModel):

    transaction\_id: str

    status: str \# e.g., succeeded, failed, pending

    message: Optional\[str\] \= None

\# \--- MCP Tool Registry \---

class MCPRegistry:

    """Holds definitions and schemas for available tools."""

    \_tools: Dict\[str, Dict\[str, Any\]\] \= {

        "get\_current\_weather": {

            "description": "Fetches the current weather conditions for a specified city.",

            "endpoint": "https://api.weatherapi.com/v1/current.json", \# Example REAL API

            "method": "GET",

            "params\_schema": GetWeatherParams, \# Query params schema

            "response\_schema": GetWeatherResponse,

            "auth\_required": "WEATHERAPI\_KEY" \# Environment variable name for the API key

        },

        "process\_stripe\_payment": {

            "description": "Processes a one-time payment using Stripe.",

            "endpoint": "https://api.stripe.com/v1/charges", \# EXAMPLE Stripe API endpoint

            "method": "POST",

            "body\_schema": ProcessPaymentParams, \# Request body schema

            "response\_schema": ProcessPaymentResponse,

            "auth\_required": "STRIPE\_SECRET\_KEY" \# Needs Stripe Secret Key

        },

        \# Add more tools: internal APIs, database lookups, etc.

        "lookup\_internal\_order": {

             "description": "Looks up order details in the internal order database.",

             "endpoint": "/api/v1/internal/orders", \# Example \*internal\* route (could call another FastAPI endpoint or DB directly)

             "method": "GET",

             "params\_schema": type("OrderLookupParams", (BaseModel,), {"order\_id": str}), \# Inline Pydantic model

             "response\_schema": type("OrderLookupResponse", (BaseModel,), {"status": str, "items": list, "total": float}),

             "auth\_required": None \# Assumes internal auth handled differently or not needed

        }

    }

    @classmethod

    def get\_tool\_definition(cls, tool\_name: str) \-\> Optional\[Dict\[str, Any\]\]:

        return cls.\_tools.get(tool\_name)

    @classmethod

    def get\_all\_tool\_info\_for\_llm(cls) \-\> List\[Dict\[str, Any\]\]:

        """Formats tool definitions for LLM function/tool calling prompts."""

        tool\_info \= \[\]

        for name, definition in cls.\_tools.items():

             schema\_model: Optional\[Type\[BaseModel\]\] \= definition.get("body\_schema") or definition.get("params\_schema")

             parameters \= {"type": "object", "properties": {}, "required": \[\]} \# Default empty schema

             if schema\_model:

                  try:

                      \# Generate JSON schema from Pydantic model

                      schema \= schema\_model.model\_json\_schema()

                      parameters\["properties"\] \= schema.get("properties", {})

                      \# Pydantic v2 doesn't put 'required' in top level by default unless field isn't optional

                      \# We need to infer required fields (those not Optional or having no default)

                      required\_fields \= \[\]

                      for prop\_name, prop\_details in parameters\["properties"\].items():

                           \# Basic check: if 'default' is not present and type isn't 'Optional\[...\]' (more complex to check precisely)

                           \# A field is required if it's not Optional and has no default.

                           \# This simplified check assumes fields without defaults are required.

                           is\_optional \= 'anyOf' in prop\_details and any('type' in t and t\['type'\] \== 'null' for t in prop\_details\['anyOf'\])

                           if 'default' not in prop\_details and not is\_optional:

                                required\_fields.append(prop\_name)

                      parameters\["required"\] \= required\_fields

                  except Exception as e:

                       logger.error(f"Failed to generate JSON schema for MCP tool '{name}': {e}")

                       \# Skip adding this tool or add with warning? Skipping for now.

                       continue

             \# Format for OpenAI Function Calling / Tool Use

             tool\_info.append({

                  "type": "function",

                  "function": {

                      "name": name,

                      "description": definition\["description"\],

                      "parameters": parameters,

                  }

             })

        return tool\_info

\# \--- MCP Client Implementation \---

class MCPClient:

    """Client for executing tools defined in the MCP Registry via HTTP."""

    \# TODO: Add Circuit Breaker and Retry logic (e.g., using httpx-retry or resilience4py)

    async def execute\_tool(self, tool\_name: str, parameters: dict) \-\> Dict\[str, Any\]:

        """Executes an MCP tool with validation, HTTP call, and response validation."""

        log \= logger.bind(trace\_id=trace\_id\_var.get(), service="MCPClient", tool=tool\_name)

        log.info(f"Executing MCP tool request...")

        log.debug(f"Raw parameters received: {parameters}")

        tool\_def \= MCPRegistry.get\_tool\_definition(tool\_name)

        if not tool\_def:

            log.error(f"Tool '{tool\_name}' not found in MCP Registry."); return {"success": False, "error": f"Tool '{tool\_name}' not found."}

        \# 1\. Validate Input Parameters

        input\_schema: Optional\[Type\[BaseModel\]\] \= tool\_def.get("body\_schema") or tool\_def.get("params\_schema")

        validated\_data \= None

        if input\_schema:

            try:

                \# Use model\_validate for Pydantic V2

                validated\_data \= input\_schema.model\_validate(parameters)

                log.debug(f"Input parameters validated successfully: {validated\_data.model\_dump()}")

            except ValidationError as e:

                log.warning(f"Input validation failed for tool '{tool\_name}': {e.errors()}")

                return {"success": False, "error": f"Invalid parameters for tool '{tool\_name}'.", "details": e.errors()}

        else:

             validated\_data \= parameters \# No schema, pass raw params (use with caution)

             log.debug("No input schema defined, passing raw parameters.")

        \# 2\. Prepare HTTP Request

        method \= tool\_def.get("method", "GET").upper()

        endpoint \= tool\_def.get("endpoint")

        if not endpoint: return {"success": False, "error": f"Endpoint not defined for tool '{tool\_name}'."}

        \# Handle Authentication

        headers \= {"Content-Type": "application/json", "Accept": "application/json"}

        auth\_key\_name \= tool\_def.get("auth\_required")

        auth\_token \= None

        if auth\_key\_name:

             auth\_token \= os.getenv(auth\_key\_name)

             if not auth\_token:

                  log.error(f"Required API key '{auth\_key\_name}' not found in environment for tool '{tool\_name}'.")

                  return {"success": False, "error": f"Authentication key '{auth\_key\_name}' missing for tool '{tool\_name}'."}

             \# Add appropriate header (Bearer common, but might vary)

             \# Example assumes Bearer, adjust if tool needs different auth (e.g., Basic, X-API-Key)

             headers\['Authorization'\] \= f"Bearer {auth\_token}"

             log.debug(f"Added Authorization header using env var '{auth\_key\_name}'.")

        \# Prepare body/params

        json\_payload \= None

        query\_params \= None

        request\_data \= validated\_data.model\_dump() if isinstance(validated\_data, BaseModel) else validated\_data

        if method in \["POST", "PUT", "PATCH"\] and request\_data:

            json\_payload \= request\_data

        elif method \== "GET" and request\_data:

            \# Filter out None values for cleaner GET requests

            query\_params \= {k: v for k, v in request\_data.items() if v is not None}

        \# 3\. Execute HTTP Request

        log.info(f"Making {method} request to endpoint: {endpoint}")

        try:

            \# TODO: Incorporate circuit breaker/retries here before the call

            async with httpx.AsyncClient(timeout=30.0, follow\_redirects=True) as client:

                response \= await client.request(

                    method=method, url=endpoint, headers=headers, json=json\_payload, params=query\_params

                )

                log.debug(f"Tool '{tool\_name}' raw response status: {response.status\_code}")

                response.raise\_for\_status() \# Raise HTTPStatusError for 4xx/5xx

                response\_data \= response.json()

                log.success(f"Tool '{tool\_name}' executed successfully via API.")

                \# 4\. Validate Response (Optional but recommended)

                output\_schema: Optional\[Type\[BaseModel\]\] \= tool\_def.get("response\_schema")

                if output\_schema:

                    try:

                        validated\_response \= output\_schema.model\_validate(response\_data)

                        log.debug("Tool response validated successfully against schema.")

                        \# Return validated data (as dict)

                        return {"success": True, "data": validated\_response.model\_dump()}

                    except ValidationError as e:

                        log.warning(f"Response validation failed for tool '{tool\_name}': {e.errors()}")

                        \# Return raw data but indicate validation failure

                        return {"success": True, "data": response\_data, "validation\_error": f"Response schema mismatch: {e.errors()}"}

                else:

                    \# No output schema, return raw data

                    log.debug("No output schema defined, returning raw response data.")

                    return {"success": True, "data": response\_data}

        except httpx.HTTPStatusError as e:

            response\_text \= e.response.text\[:500\] \# Limit error text length

            log.error(f"HTTP error executing tool '{tool\_name}': Status {e.response.status\_code}, Response: {response\_text}")

            return {"success": False, "error": f"Tool API failed with status {e.response.status\_code}", "details": response\_text}

        except httpx.RequestError as e:

            log.error(f"Network/Request error executing tool '{tool\_name}': {e}")

            return {"success": False, "error": f"Network or request error: {e}"}

        except Exception as e:

            log.exception(f"Unexpected error executing tool '{tool\_name}': {e}")

            return {"success": False, "error": f"Unexpected error during tool execution: {e}"}

\# Singleton instance

mcp\_client \= MCPClient()

\`\`\`

\---

\*\*4. Update AI Service (\`ai\_service.py\`)\*\*

\*   Add method to handle tool calls.

\*   Modify \`generate\_chat\_response\` to potentially use tools.

\`\`\`python

\# promptos\_backend/app/services/ai\_service.py

import asyncio

from openai import AsyncOpenAI, OpenAIError

from openai.types.chat import ChatCompletionMessageToolCall, ChatCompletionMessage \# Import tool call types

from google.generativeai import GenerativeModel, configure as configure\_google\_ai

from google.generativeai.types import GenerationConfig, HarmCategory, HarmBlockThreshold, GenerateContentResponse, Content, Part, FunctionCall \# Import FunctionCall for Gemini

from app.core.config import settings

from loguru import logger

from typing import List, Dict, Union, AsyncGenerator, cast, Optional, Tuple

from app.core.logging\_config import trace\_id\_var

import json \# For parsing tool arguments

\# Import MCP client and registry to execute tools and get definitions

from app.services.mcp\_service import mcp\_client, MCPRegistry

\# (Keep Client Initialization, Safety/Gen Configs, Types, Conversion Helper \- same as before)

aclient\_openai: AsyncOpenAI | None \= None; gemini\_model: GenerativeModel | None \= None

if settings.OPENAI\_API\_KEY: try: aclient\_openai \= AsyncOpenAI(api\_key=settings.OPENAI\_API\_KEY, max\_retries=2, timeout=45.0); logger.info('\[AI Service\] OpenAI client init OK.') except Exception as e: logger.error(f'\[AI Service\] OpenAI client init FAIL: {e}')

else: logger.warning('\[AI Service\] OPENAI\_API\_KEY missing.')

if settings.GEMINI\_API\_KEY: try: configure\_google\_ai(api\_key=settings.GEMINI\_API\_KEY); gemini\_model\_name \= getattr(settings, 'GEMINI\_MODEL', "gemini-1.5-flash-latest"); gemini\_model \= GenerativeModel(gemini\_model\_name); logger.info(f'\[AI Service\] Gemini client init OK: {gemini\_model\_name}.') except Exception as e: logger.error(f'\[AI Service\] Gemini client init FAIL: {e}')

else: logger.warning('\[AI Service\] GEMINI\_API\_KEY missing.')

gemini\_safety\_settings\_default \= \[ { "category": HarmCategory.HARM\_CATEGORY\_HARASSMENT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE }, { "category": HarmCategory.HARM\_CATEGORY\_HATE\_SPEECH, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE }, { "category": HarmCategory.HARM\_CATEGORY\_SEXUALLY\_EXPLICIT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE }, { "category": HarmCategory.HARM\_CATEGORY\_DANGEROUS\_CONTENT, "threshold": HarmBlockThreshold.BLOCK\_MEDIUM\_AND\_ABOVE }, \]

gemini\_generation\_config\_default \= GenerationConfig(temperature=0.7)

OpenAIMessage \= Dict\[str, Union\[str, Optional\[List\[ChatCompletionMessageToolCall\]\]\]\] \# Allow tool\_calls in assistant msg

\# Gemini Types remain similar, handled internally

def convert\_openai\_to\_gemini(messages: List\[OpenAIMessage\]) \-\> List\[Content\]:

    \# (Conversion logic remains the same \- may need enhancement for tool call results)

    gemini\_messages: List\[Content\] \= \[\]; current\_role \= None; current\_parts: List\[Part\] \= \[\]

    if not messages: return gemini\_messages

    for msg in messages:

        role \= msg.get("role"); content \= msg.get("content", ""); gemini\_role \= "model" if role \== "assistant" else "user"

        \# Basic handling for tool call results (OpenAI \-\> Gemini format needs careful mapping)

        if role \== "tool": gemini\_role \= "function" \# Gemini uses 'function' role for tool results

        if role \== "system": \# Basic prepend/note handling

            if gemini\_messages and gemini\_messages\[0\].get("role") \== "user": gemini\_messages\[0\]\['parts'\]\[0\]\['text'\] \= f"\[System Prompt: {content}\]\\n\\n{gemini\_messages\[0\]\['parts'\]\[0\]\['text'\]}"

            elif current\_role \== "user": current\_parts.append(Part(text=f"\\n\[System Note: {content}\]"))

            else:

                if current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))

                current\_role \= "user"; current\_parts \= \[Part(text=f"\[System Note: {content}\]")\]

            continue

        \# Handle actual message content

        if current\_role \== gemini\_role:

            if content: current\_parts.append(Part(text=str(content))) \# Ensure content is string

            \# TODO: Handle potential tool\_calls in assistant messages if needed for Gemini history

        else:

            if current\_role and current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))

            current\_role \= gemini\_role; current\_parts \= \[\]

            if content: current\_parts.append(Part(text=str(content)))

            \# TODO: Handle potential tool\_calls here too for start of turn

    if current\_role and current\_parts: gemini\_messages.append(Content(role=current\_role, parts=current\_parts))

    return gemini\_messages

P

\# \--- Stream Processors (Helpers \- No changes needed) \---

async def \_openai\_stream\_processor(stream: AsyncGenerator, log: logger, is\_fallback: bool \= False) \-\> AsyncGenerator\[str, None\]:

    \# (Same as before)

    fb\_prefix \= "(FB) " if is\_fallback else ""; chunk\_count \= 0

    try:

        async for chunk in stream: content \= chunk.choices\[0\].delta.content;

        if content: chunk\_count \+= 1; yield content

        log.info(f"{fb\_prefix}OpenAI stream finished ({chunk\_count} chunks).")

    except Exception as e\_stream: log.error(f"Error {fb\_prefix}OpenAI stream: {e\_stream}", exc\_info=True); yield f"\\n\[STREAM\_ERROR{'(FB)' if is\_fallback else ''}: OpenAI failed: {e\_stream}\]"

async def \_gemini\_stream\_processor(stream: AsyncGenerator, log: logger, provider\_name: str, is\_fallback: bool \= False) \-\> AsyncGenerator\[str, None\]:

    \# (Same as before)

    fb\_prefix \= "(FB) " if is\_fallback else ""; chunk\_count \= 0

    try:

        async for chunk in stream:

            if not hasattr(chunk, 'text') or chunk.text is None: block\_reason \= getattr(getattr(chunk, 'prompt\_feedback', None), 'block\_reason', 'Unknown'); log.warning(f"Gemini {fb\_prefix}stream chunk blocked/empty. Reason: {block\_reason}"); continue

            chunk\_count \+= 1; yield chunk.text

    except Exception as e\_stream\_gm: log.error(f"Error {fb\_prefix}Gemini stream: {e\_stream\_gm}", exc\_info=True); yield f"\\n\[STREAM\_ERROR{'(FB)' if is\_fallback else ''}: Gemini failed: {e\_stream\_gm}\]"

    finally: log.info(f"Gemini {fb\_prefix}stream finished ({chunk\_count} chunks).")

\# \--- Main AI Service Function (Modified for Tool Use) \---

async def generate\_chat\_response(

    messages: List\[OpenAIMessage\],

    use\_gemini\_fallback: bool \= True,

    stream: bool \= False,

    model\_override: Optional\[str\] \= None,

    enable\_tools: bool \= True, \# \<-- New flag to enable tool use

    max\_tool\_iterations: int \= 3 \# Limit recursive tool calls

) \-\> Union\[str, AsyncGenerator\[str, None\]\]:

    """

    Generates chat response, potentially using tools via MCP if enabled.

    Handles OpenAI and Gemini (with fallback), streaming, and tool calls.

    """

    log \= logger.bind(trace\_id=trace\_id\_var.get(), service="AI\_Service")

    if not messages: log.warning("Empty messages."); async def empty\_gen(): yield ""; return empty\_gen() if stream else ""

    openai\_model\_to\_use \= model\_override or getattr(settings, "OPENAI\_CHAT\_MODEL", "gpt-4o-mini") \# Use specific chat model setting

    gemini\_model\_instance \= gemini\_model \# Use configured instance

    primary\_provider \= 'openai' if aclient\_openai else 'gemini'; secondary\_provider \= 'gemini' if primary\_provider \== 'openai' else 'openai';

    provider\_used \= primary\_provider

    \# Get tool definitions if tools are enabled

    tools\_for\_llm \= MCPRegistry.get\_all\_tool\_info\_for\_llm() if enable\_tools else None

    if enable\_tools: log.info(f"Tool use enabled. Providing {len(tools\_for\_llm or \[\])} tools to LLM.")

    \# \--- Main Loop for Potential Tool Calls \---

    current\_messages \= messages\[:\] \# Work on a copy

    tool\_iterations \= 0

    while tool\_iterations \< max\_tool\_iterations:

        tool\_iterations \+= 1

        log.info(f"Attempting chat completion (Iteration: {tool\_iterations}). Primary: {provider\_used}, Stream: {stream}")

        completion\_result \= None

        error\_primary \= None

        assistant\_message: Optional\[ChatCompletionMessage\] \= None \# For OpenAI tool calls

        \# \--- Attempt API Call (Primary Provider) \---

        try:

            if provider\_used \== 'openai' and aclient\_openai:

                \# \--- OpenAI Call \---

                log.debug(f"Calling OpenAI model: {openai\_model\_to\_use}")

                if stream and not enable\_tools: \# Streaming only works reliably without tool calls for now

                    response\_stream \= await aclient\_openai.chat.completions.create(model=openai\_model\_to\_use, messages=current\_messages, temperature=0.7, stream=True)

                    log.info("OpenAI stream initiated (no tools)."); return \_openai\_stream\_processor(response\_stream, log)

                else: \# Non-streaming or with tools enabled

                    completion\_params \= {"model": openai\_model\_to\_use, "messages": current\_messages, "temperature": 0.7}

                    if tools\_for\_llm:

                        completion\_params\["tools"\] \= tools\_for\_llm

                        completion\_params\["tool\_choice"\] \= "auto" \# Let model decide or set specific tool

                    completion \= await aclient\_openai.chat.completions.create(\*\*completion\_params)

                    assistant\_message \= completion.choices\[0\].message

                    completion\_result \= assistant\_message.content \# May be None if tool call requested

                    log.info("OpenAI completion successful.")

            elif provider\_used \== 'gemini' and gemini\_model\_instance:

                 \# \--- Gemini Call \---

                 log.debug(f"Calling Gemini model: {gemini\_model\_instance.model\_name}")

                 gemini\_messages \= convert\_openai\_to\_gemini(current\_messages)

                 if not gemini\_messages: raise ValueError("No messages for Gemini.")

                 if stream and not enable\_tools: \# Streaming only works reliably without tool calls for now

                     response\_stream \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, stream=True, generation\_config=gemini\_generation\_config\_default, safety\_settings=gemini\_safety\_settings\_default)

                     log.info("Gemini stream initiated (no tools)."); return \_gemini\_stream\_processor(response\_stream, log, provider\_used)

                 else: \# Non-streaming or with tools enabled

                      gen\_params \= {"generation\_config": gemini\_generation\_config\_default, "safety\_settings": gemini\_safety\_settings\_default}

                      if tools\_for\_llm:

                           \# Convert OpenAI tool format to Gemini format if needed by SDK version

                           \# Assuming SDK handles OpenAI format or requires specific Gemini FunctionDeclaration format

                           gen\_params\["tools"\] \= tools\_for\_llm \# Check if SDK supports this directly

                           \# gen\_params\["tool\_config"\] \= ... \# Optional tool config

                      response \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, \*\*gen\_params)

                      if not response.candidates or not response.candidates\[0\].content.parts: block\_reason \= getattr(getattr(response, 'prompt\_feedback', None), 'block\_reason', 'Blocked/Empty'); log.error(f"Gemini response blocked/empty. Reason: {block\_reason}"); raise ValueError(f"Gemini blocked/empty: {block\_reason}")

                      \# Check for function calls in Gemini response

                      first\_candidate \= response.candidates\[0\]

                      if first\_candidate.content.parts and isinstance(first\_candidate.content.parts\[0\], FunctionCall):

                           \# Gemini requested a function call

                           tool\_call \= first\_candidate.content.parts\[0\] \# Simplified: assumes one tool call

                           log.info(f"Gemini requested tool call: {tool\_call.name}")

                           \# Mimic OpenAI tool call structure for downstream processing

                           assistant\_message \= ChatCompletionMessage( \# Create mock OpenAI message

                                role="assistant",

                                content=None,

                                tool\_calls=\[ChatCompletionMessageToolCall(

                                     id=f"gemini\_call\_{uuid.uuid4().hex\[:8\]}", \# Generate an ID

                                     function=ChatCompletionMessageToolCall.Function(

                                          name=tool\_call.name,

                                          arguments=json.dumps(tool\_call.args) \# Convert dict args to JSON string

                                     ),

                                     type="function"

                                )\]

                           )

                      else: \# Normal text response

                          completion\_result \= "".join(part.text for part in first\_candidate.content.parts if hasattr(part, 'text') and part.text)

                      log.info("Gemini completion successful.")

            else: raise RuntimeError(f"AI provider '{provider\_used}' unavailable.")

            \# \--- Check for Tool Calls (OpenAI format used as intermediate) \---

            if enable\_tools and assistant\_message and assistant\_message.tool\_calls:

                 log.info(f"LLM requested {len(assistant\_message.tool\_calls)} tool call(s).")

                 \# Append assistant's message (with tool call request) to history

                 current\_messages.append(assistant\_message.model\_dump(exclude\_unset=True))

                 tool\_results \= \[\]

                 \# Execute tools requested by the LLM

                 for tool\_call in assistant\_message.tool\_calls:

                      tool\_name \= tool\_call.function.name

                      tool\_id \= tool\_call.id

                      try:

                           tool\_args\_str \= tool\_call.function.arguments

                           tool\_args \= json.loads(tool\_args\_str) \# Parse JSON arguments

                           log.info(f"Executing tool '{tool\_name}' with args: {tool\_args}")

                           \# Use MCP client to execute

                           mcp\_result \= await mcp\_client.execute\_tool(tool\_name, tool\_args)

                           log.info(f"MCP Result for '{tool\_name}': Success={mcp\_result.get('success')}")

                           \# Format result for LLM (must be string)

                           tool\_result\_content \= json.dumps(mcp\_result) \# Send full result back

                      except json.JSONDecodeError:

                           log.error(f"Failed to parse arguments for tool '{tool\_name}': {tool\_call.function.arguments}")

                           tool\_result\_content \= json.dumps({"success": False, "error": "Invalid arguments format."})

                      except Exception as tool\_exec\_err:

                           log.exception(f"Error executing tool '{tool\_name}': {tool\_exec\_err}")

                           tool\_result\_content \= json.dumps({"success": False, "error": f"Failed to execute tool: {tool\_exec\_err}"})

                      \# Append tool result message to history for next LLM call

                      tool\_results.append({

                          "role": "tool",

                          "tool\_call\_id": tool\_id,

                          "name": tool\_name,

                          "content": tool\_result\_content,

                      })

                 current\_messages.extend(tool\_results) \# Add all tool results

                 continue \# Go back to the start of the loop for the next LLM call with tool results

            \# \--- No Tool Call, Regular Response \---

            elif completion\_result is not None: \# Check if we got text content

                 log.info("LLM generated direct text response.")

                 if stream: \# This path shouldn't be hit if stream=True and enable\_tools=False, handled above

                      async def single\_res\_gen(): yield completion\_result

                      return single\_res\_gen()

                 else:

                      return completion\_result \# Return final text response

            else:

                 \# No content and no tool call? Unexpected.

                 log.warning(f"{provider\_used} response had no content and no tool calls.")

                 raise ValueError(f"{provider\_used} returned neither content nor tool calls")

        except Exception as e\_primary: \# Handle primary provider failure

             log.error(f"Primary provider ({provider\_used}) failed: {e\_primary}", exc\_info=settings.LOG\_LEVEL.upper()=="DEBUG")

             if not use\_gemini\_fallback or secondary\_provider \== primary\_provider:

                 if stream: async def err\_gen(): yield f"\\n\[STREAM\_ERROR: Primary provider failed: {e\_primary}\]"; return err\_gen()

                 else: raise e\_primary \# No fallback, re-raise

             else:

                 error\_primary \= e\_primary \# Store error and try fallback

                 provider\_used \= secondary\_provider \# Switch to fallback provider

                 log.warning(f"Attempting fallback to {provider\_used}...")

                 \# Reset assistant\_message before fallback attempt

                 assistant\_message \= None

                 completion\_result \= None

                 \# Fallback logic will run on the next iteration if loop continues,

                 \# or immediately if we add the fallback logic here directly.

                 \# For simplicity, let's break the loop and handle fallback after.

                 break \# Exit loop to handle fallback below

    \# \--- Fallback Logic (If Primary Failed and Fallback Enabled) \---

    if error\_primary and use\_gemini\_fallback and provider\_used \== secondary\_provider:

         log.info(f"Executing fallback call to {provider\_used}...")

         try:

              \# \--- Repeat API Call logic for the fallback provider \---

              if provider\_used \== 'openai' and aclient\_openai:

                   log.debug(f"Fallback: Using OpenAI model: {openai\_model\_to\_use}")

                   completion\_params \= {"model": openai\_model\_to\_use, "messages": current\_messages, "temperature": 0.7}

                   if tools\_for\_llm: completion\_params\["tools"\] \= tools\_for\_llm; completion\_params\["tool\_choice"\] \= "auto"

                   completion \= await aclient\_openai.chat.completions.create(\*\*completion\_params)

                   assistant\_message \= completion.choices\[0\].message; completion\_result \= assistant\_message.content

                   log.info("Fallback OpenAI completion successful.")

              elif provider\_used \== 'gemini' and gemini\_model\_instance:

                   log.debug(f"Fallback: Using Gemini model: {gemini\_model\_instance.model\_name}")

                   gemini\_messages \= convert\_openai\_to\_gemini(current\_messages);

                   if not gemini\_messages: raise ValueError("No messages for Gemini fallback.")

                   gen\_params \= {"generation\_config": gemini\_generation\_config\_default, "safety\_settings": gemini\_safety\_settings\_default}

                   if tools\_for\_llm: gen\_params\["tools"\] \= tools\_for\_llm

                   response \= await gemini\_model\_instance.generate\_content\_async(gemini\_messages, \*\*gen\_params)

                   if not response.candidates or not response.candidates\[0\].content.parts: block\_reason \= getattr(getattr(response, 'prompt\_feedback', None), 'block\_reason', 'Blocked/Empty'); raise ValueError(f"Fallback Gemini blocked/empty: {block\_reason}")

                   \# Check for tool calls in fallback

                   first\_candidate \= response.candidates\[0\];

                   if first\_candidate.content.parts and isinstance(first\_candidate.content.parts\[0\], FunctionCall):

                        tool\_call \= first\_candidate.content.parts\[0\]; log.info(f"Fallback Gemini requested tool call: {tool\_call.name}")

                        assistant\_message \= ChatCompletionMessage(role="assistant", content=None, tool\_calls=\[ChatCompletionMessageToolCall(id=f"gemini\_fb\_call\_{uuid.uuid4().hex\[:8\]}", function=ChatCompletionMessageToolCall.Function(name=tool\_call.name, arguments=json.dumps(tool\_call.args)), type="function")\])

                   else: completion\_result \= "".join(part.text for part in first\_candidate.content.parts if hasattr(part, 'text') and part.text)

                   log.info("Fallback Gemini completion successful.")

              else: raise RuntimeError(f"Fallback AI provider '{provider\_used}' unavailable.")

              \# \--- Handle Tool Calls AGAIN if fallback requested them \---

              if enable\_tools and assistant\_message and assistant\_message.tool\_calls:

                    log.warning("Fallback LLM requested tool calls. Max iterations reached or complex flow needed.")

                    \# Decide how to handle: return tool request? Error? Simple message?

                    return "Agent needs to use tools, but reached processing limit after fallback." \# Simplified response

              \# \--- Handle Fallback Text Response \---

              elif completion\_result is not None:

                    log.info("Fallback provider generated direct text response.")

                    if stream: async def fb\_res\_gen(): yield completion\_result; return fb\_res\_gen()

                    else: return completion\_result

              else:

                    log.error("Fallback provider response had no content and no tool calls.")

                    raise ValueError(f"Fallback {provider\_used} returned neither content nor tool calls")

         except Exception as e\_fallback: \# Handle Fallback Failure

              log.error(f"Fallback provider ({provider\_used}) also failed: {e\_fallback}", exc\_info=settings.LOG\_LEVEL.upper()=="DEBUG")

              error\_message \= f"All AI providers failed. Primary ({primary\_provider}): {e\_primary}. Fallback ({provider\_used}): {e\_fallback}"

              if stream: async def both\_fail\_gen(): yield f"\\n\[STREAM\_ERROR: {error\_message}\]"; return both\_fail\_gen()

              else: raise RuntimeError(error\_message) from e\_fallback

    \# If loop finished due to max iterations or other condition without returning

    final\_message \= "Agent reached processing limit or encountered an issue."

    log.warning(final\_message)

    if stream: async def limit\_gen(): yield final\_message; return limit\_gen()

    else: return final\_message

\`\`\`

\---

\*\*5. Update Worker Tasks (\`tasks\_agent.py\`)\*\*

\*   Modify \`process\_agent\_command\_task\` to use the potentially multi-step flow involving tool calls.

\`\`\`python

\# promptos\_backend/app/worker/tasks\_agent.py

from app.worker.celery\_app import celery\_app

from loguru import logger

from app.core.logging\_config import trace\_id\_var

import uuid

import asyncio

from typing import Dict, Any, Optional, List

\# Import agent engine and tools/actions

try:

    from app.services import ai\_service \# Import AI service

    from app.tools.basic\_actions import ACTION\_MAP \# Keep action map for direct calls if needed

    from app.services.mcp\_service import mcp\_client \# Import MCP client

    ENGINE\_AVAILABLE \= True

    logger.info("Agent engine dependencies loaded successfully.")

except ImportError as e:

     logger.error(f"Could not import agent dependencies, agent tasks may fail: {e}", exc\_info=True)

     ENGINE\_AVAILABLE \= False

     \# Define dummy objects

     async def dummy\_ai\_call(\*args, \*\*kwargs): return "AI Service Unavailable"

     ai\_service \= type('obj', (object,), {'generate\_chat\_response': dummy\_ai\_call})()

     async def dummy\_mcp\_call(\*args, \*\*kwargs): return {"success": False, "error": "MCP Unavailable"}

     mcp\_client \= type('obj', (object,), {'execute\_tool': dummy\_mcp\_call})()

     ACTION\_MAP \= {}

@celery\_app.task(bind=True, name="agent.process\_command", max\_retries=1, default\_retry\_delay=30, acks\_late=True) \# Fewer retries for complex agent tasks?

def process\_agent\_command\_task(self, prompt: str, user\_id: str | None \= None, context: dict | None \= None, trace\_id: str | None \= None):

    """

    Celery task to handle processing a command using the AI service,

    potentially involving multiple LLM calls and MCP tool executions.

    """

    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)

    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=self.request.id, user\_id=user\_id or "N/A", prompt\_preview=prompt\[:80\]+"...")

    log.info("Received agent command task for advanced processing.")

    if not ENGINE\_AVAILABLE: log.error("Agent dependencies unavailable."); return {"status": "error", "message": "Agent dependencies unavailable"}

    if not context: context \= {} \# Ensure context is a dict

    \# \--- Main Agent Logic Loop (Handled by AI Service Now) \---

    \# The complexity of intent \-\> tool \-\> response is now encapsulated within ai\_service

    \# We just need to manage the initial call and the final result.

    \# Initial message history for the agent call

    messages: List\[ai\_service.OpenAIMessage\] \= \[

        {"role": "system", "content": "You are PromptOS, an AI agent capable of understanding commands and using tools to fulfill requests. Available tools will be provided."},

        \# Add user context if available

        \# {"role": "user", "content": f"\[User Context: ID={user\_id}, OtherInfo={context.get('user\_info')}\]"}, \# Example

        {"role": "user", "content": prompt}

    \]

    \# Include previous context/history if passed in \`context\` dict?

    \# if context and 'history' in context and isinstance(context\['history'\], list):

    \#    messages \= context\['history'\] \+ messages \# Prepend history

    try:

        log.info("Calling AI service with tool support enabled...")

        \# Run the potentially multi-step generate\_chat\_response

        \# We run the async function within the sync Celery task

        final\_response \= asyncio.run(

            ai\_service.generate\_chat\_response(

                messages=messages,

                stream=False, \# Don't stream the final result for Celery task result

                enable\_tools=True \# IMPORTANT: Enable tool usage

            )

        )

        if not isinstance(final\_response, str):

             \# Should not happen if stream=False and no errors, but handle anyway

             log.error(f"AI service returned unexpected type: {type(final\_response)}")

             raise TypeError("AI service did not return a final string response.")

        log.success(f"Agent command processing completed successfully.")

        final\_result \= {

            "status": "completed",

            "intent\_detected": "inferred\_by\_llm", \# Intent is now implicit in the conversation

            "message": final\_response, \# The final text response from the LLM

            "details": {"intermediate\_steps\_omitted": True}, \# Indicate tools might have run

            "job\_id": self.request.id

        }

        log.debug(f"Final task result: {final\_result}")

        return final\_result

    except Exception as e:

        log.exception("Error encountered during agent command processing task.")

        \# Retry logic (same as before)

        try: retry\_countdown \= int((self.default\_retry\_delay or 30\) \* (2 \*\* self.request.retries)); log.warning(f"Retrying task in {retry\_countdown}s (Attempt {self.request.retries \+ 1}/{self.max\_retries})."); self.retry(exc=e, countdown=retry\_countdown)

        except self.MaxRetriesExceededError: log.error("Max retries exceeded for agent command."); return {"status": "failed", "message": "Task failed after max retries.", "error": str(e)}

        except Exception as retry\_err: log.exception(f"Failed to initiate retry: {retry\_err}"); raise e

    finally:

        trace\_id\_var.reset(token)

\# \--- Periodic Task \---

@celery\_app.task(name="agent.cleanup\_logs")

def cleanup\_logs\_task():

    """Example periodic task."""

    \# (Same logic as before)

    trace\_id \= str(uuid.uuid4()); token \= trace\_id\_var.set(trace\_id); log \= logger.bind(trace\_id=trace\_id, task\_name="agent.cleanup\_logs")

    try: log.info("Running periodic cleanup task (MOCK)..."); log.info("Cleanup task finished (MOCK)."); return {"status": "success"}

    except Exception as e: log.exception("Error during periodic cleanup task."); return {"status": "error", "detail": str(e)}

    finally: trace\_id\_var.reset(token)

\`\`\`

\---

\*\*5. Update \`app/tools/basic\_actions.py\`\*\*

\*   Make actions primarily call \`mcp\_client.execute\_tool\`.

\`\`\`python

\# promptos\_backend/app/tools/basic\_actions.py

from loguru import logger

import asyncio

from app.core.logging\_config import trace\_id\_var

from app.services.mcp\_service import mcp\_client \# Import MCP client

from typing import Dict, Any, Optional

\# This file now mainly defines actions that MAP intents/LLM decisions to MCP tool calls.

\# The complex logic resides within the services called by MCP.

async def get\_weather\_action(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Action wrapper to call the MCP 'get\_current\_weather' tool."""

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="get\_weather\_action")

    if not context or "location" not in context:

        log.warning("Missing location parameter for get\_weather\_action.")

        return {"success": False, "message": "Please specify a location."}

    location \= context.get("location")

    unit \= context.get("unit", "metric") \# Default unit if not specified

    log.info(f"Calling MCP: get\_current\_weather for {location} (unit: {unit})")

    mcp\_result \= await mcp\_client.execute\_tool(

        "get\_current\_weather",

        {"location": location, "unit": unit}

    )

    log.debug(f"MCP response: {mcp\_result}")

    \# Format the result for the final response

    if mcp\_result.get("success"):

        weather\_data \= mcp\_result.get("data", {})

        return {

            "success": True,

            "message": f"The current weather in {weather\_data.get('location', location)} is {weather\_data.get('condition', 'N/A')} with a temperature of {weather\_data.get('temperature', '?')}°{weather\_data.get('unit', '').upper()}.",

            "details": weather\_data

        }

    else:

        return {

            "success": False,

            "message": f"Sorry, I couldn't get the weather for {location}. Error: {mcp\_result.get('error', 'Unknown MCP error')}",

            "details": mcp\_result.get("details")

        }

async def process\_payment\_action(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Action wrapper to call the MCP 'process\_stripe\_payment' tool."""

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="process\_payment\_action")

    if not context: context \= {}

    \# Extract required parameters (amount, currency, userId, source\_token)

    \# These should ideally come parsed from the LLM tool call arguments

    amount \= context.get("amount")

    currency \= context.get("currency", "USD")

    user\_id \= context.get("user\_id") \# Might come from authenticated user context

    source\_token \= context.get("source\_token") \# e.g., stripe token from frontend

    if not all(\[amount, user\_id, source\_token\]):

        missing \= \[p for p in \['amount', 'user\_id', 'source\_token'\] if not context.get(p)\]

        log.warning(f"Missing required parameters for payment: {missing}")

        return {"success": False, "message": f"Missing required payment parameters: {', '.join(missing)}."}

    log.info(f"Calling MCP: process\_stripe\_payment for user {user\_id}, amount {amount} {currency}")

    mcp\_result \= await mcp\_client.execute\_tool(

        "process\_stripe\_payment",

        {"amount": amount, "currency": currency, "userId": user\_id, "source\_token": source\_token}

    )

    log.debug(f"MCP response: {mcp\_result}")

    if mcp\_result.get("success"):

        payment\_data \= mcp\_result.get("data", {})

        return {

            "success": True,

            "message": f"Payment status: {payment\_data.get('status', 'Unknown')}. Transaction ID: {payment\_data.get('transaction\_id', 'N/A')}.",

            "details": payment\_data

        }

    else:

        return {

            "success": False,

            "message": f"Payment failed. Error: {mcp\_result.get('error', 'Unknown MCP error')}",

            "details": mcp\_result.get("details")

        }

\# \--- Keep MOCK actions for things not yet tied to MCP \---

async def sync\_env(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Placeholder: Simulates syncing environment configuration."""

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="sync\_env"); target \= context.get("target", "default") if context else "default"; log.info(f"Executing sync\_env for '{target}' (MOCK)..."); await asyncio.sleep(0.1); log.info("sync\_env completed (MOCK)."); return {"success": True, "message": f"Environment '{target}' synced (Mock)."}

async def push\_zip(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Placeholder: Simulates pushing a ZIP file."""

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="push\_zip"); file\_path \= context.get("file\_path", "N/A") if context else "N/A"; destination \= context.get("destination", "N/A") if context else "N/A"; log.info(f"Executing push\_zip: '{file\_path}' to '{destination}' (MOCK)..."); if file\_path \== "N/A" or destination \== "N/A": log.warning("Missing params."); return {"success": False, "message": "Missing file\_path or destination."}; await asyncio.sleep(0.1); log.info("push\_zip completed (MOCK)."); return {"success": True, "message": f"File '{file\_path}' pushed to '{destination}' (Mock)."}

async def generate\_architecture(context: Optional\[Dict\[str, Any\]\] \= None) \-\> Dict\[str, Any\]:

    """Placeholder: Simulates generating and deploying a service."""

    log \= logger.bind(trace\_id=trace\_id\_var.get(), tool="generate\_architecture"); service\_type \= context.get("service\_type", "unknown") if context else "unknown"; specs \= context.get("specs", {}) if context else {}; log.info(f"Executing generate\_architecture: Type '{service\_type}', Specs: {specs} (MOCK)..."); await asyncio.sleep(0.5); mock\_url \= f"http://mock-svc-{service\_type}-{uuid.uuid4().hex\[:6\]}.local"; log.success("generate\_architecture completed (MOCK)."); return {"success": True, "message": f"Service '{service\_type}' generated/deployed (Mock).", "details": {"service\_url": mock\_url}}

\# \--- Update ACTION\_MAP to reflect actual executable functions \---

\# The LLM will call functions based on the MCP registry, but the \*task\*

\# might still route based on primary intent before entering the LLM tool loop.

\# Or, remove this map entirely if all commands go through the LLM+MCP flow.

\# Keeping it for now allows direct command execution without full LLM tool loop if needed.

ACTION\_MAP: Dict\[str, callable\] \= {

    "get\_current\_weather": get\_weather\_action, \# Map intent to MCP wrapper

    "process\_stripe\_payment": process\_payment\_action, \# Map intent to MCP wrapper

    "sync\_env": sync\_env, \# Keep direct mock/placeholder actions

    "push\_zip": push\_zip,

    "generate\_architecture": generate\_architecture,

    \# Add summarize\_chat action (from previous step) if still needed directly

    \# "summarize\_chat": summarize\_chat\_action,

}

\`\`\`

\*Self-Correction:\* Refactored \`basic\_actions.py\` to primarily act as wrappers calling the \`mcp\_client\` for tool-based actions. Kept old mock actions for demonstration. LLM tool use flow is now primarily handled in \`ai\_service.py\` and the \`process\_agent\_command\_task\`.

\---

\*\*Summary of Bulk Backend Changes:\*\*

\*   \*\*MCP Service:\*\* Implemented with registry, basic client using \`httpx\`, and tool schema validation. Ready to add more tools.

\*   \*\*AI Service:\*\* Refactored \`generate\_chat\_response\` to support enabling/disabling tool use, passing tool definitions to LLM (OpenAI format assumed), handling tool call requests from LLM, calling MCP, and returning tool results back to LLM for final response generation. Limited recursion depth.

\*   \*\*Agent Worker Task:\*\* \`process\_agent\_command\_task\` now primarily orchestrates calls to the enhanced \`ai\_service\`, letting it handle the multi-step tool-use loop.

\*   \*\*Tools/Actions:\*\* Refocused \`basic\_actions.py\` to mostly be wrappers that call the corresponding \`mcp\_client.execute\_tool\`. Direct complex logic resides in external services/APIs called via MCP.

\*   \*\*WhatsApp Agent Task:\*\* \`\_process\_agent\_message\_async\` logic fully implemented, including fetching history, calling AI service, saving response, enqueuing send task, and broadcasting via WS.

\*   \*\*DB/Config/Requirements:\*\* Updated as needed to support these changes.

This represents a significant step towards the agentic vision, integrating MCP and tool calling into the core AI service and agent task.

\*\*Next:\*\* We need to implement the corresponding \*\*Frontend (\`fusion-app\`) Bulk Modifications\*\* to properly display the potentially multi-step results from the agent and handle the advanced WhatsApp features. Ready for the frontend bulk changes?

Okay, let's apply the \*\*Bulk Modifications to the Frontend (\`fusion-app\`)\*\* to align with the enhanced backend capabilities from the previous step.

\*\*Goal:\*\* Refine the UI and state management to handle complex agent command results (potentially showing intermediate steps), improve real-time updates for WhatsApp, and solidify the overall structure.

\---

\*\*PART 2: Frontend (\`fusion\_app\`) Bulk Modifications\*\*

\---

\*\*1. Update Dependencies (\`package.json\`)\*\*

\*   Add libraries for potential Markdown rendering or syntax highlighting if agent responses include code or complex formatting. Add a date formatting library.

\`\`\`bash

cd fusion\_app

npm install react-markdown remark-gfm date-fns

\# or

yarn add react-markdown remark-gfm date-fns

\`\`\`

\---

\*\*2. Update Zustand Store (\`useFusionStore.ts\`)\*\*

\*   Add state for potentially tracking agent command job progress (optional for now).

\*   Refine message/chat update logic.

\*\*\`fusion\_app/src/store/useFusionStore.ts\`\*\*

\`\`\`typescript

import { create } from 'zustand';

import { devtools, persist, createJSONStorage } from 'zustand/middleware';

import { shallow } from 'zustand/shallow';

import type { WhatsAppChatAPI, WhatsAppMessageAPI } from '@/types/whatsapp';

import type { CommandResponse as AgentCommandResponse } from '@/types/command'; // Use specific type

import { logger } from '@/utils/logger';

import apiClient from '@/lib/apiClient';

import { produce } from 'immer'; // Use Immer for easier state updates

type ViewMode \= 'whatsapp' | 'chatgpt';

type WebsocketStatus \= 'disconnected' | 'connecting' | 'connected' | 'error';

export type ChatMode \= 'human' | 'agent';

interface ChatModes { \[chatId: string\]: ChatMode; }

interface MessagesState { \[chatId: string\]: WhatsAppMessageAPI\[\]; }

interface CommandHistoryItem {

    id: string;

    type: 'prompt' | 'response' | 'error' | 'intermediate\_step';

    text: string;

    timestamp: number;

    jobId?: string | null;

    details?: Record\<string, any\> | null;

    status?: string; // Status from backend response

}

interface FusionState {

  // UI State

  activeView: ViewMode;

  // Auth State

  authToken: string | null;

  isAuthenticated: boolean;

  // WebSocket State

  websocketStatus: WebsocketStatus;

  // WhatsApp State

  chats: WhatsAppChatAPI\[\];

  activeChatId: string | null;

  messages: MessagesState;

  isChatsLoading: boolean;

  isMessagesLoading: boolean;

  chatModes: ChatModes;

  // ChatGPT / Agent Command State

  commandHistory: CommandHistoryItem\[\];

  isCommandLoading: boolean;

  activeJobId: string | null; // Track currently running async job

  // \--- ACTIONS \---

  // UI Actions

  setActiveView: (view: ViewMode) \=\> void;

  flipView: () \=\> void;

  // Auth Actions

  setAuthToken: (token: string | null) \=\> void;

  login: (username: string, password: string) \=\> Promise\<boolean\>;

  logout: () \=\> void;

  // WebSocket Actions

  setWebsocketStatus: (status: WebsocketStatus) \=\> void;

  // WhatsApp Actions

  setChats: (chats: WhatsAppChatAPI\[\]) \=\> void;

  setActiveChatId: (chatId: string | null) \=\> void;

  setMessagesForChat: (chatId: string, messages: WhatsAppMessageAPI\[\]) \=\> void;

  addMessageToChat: (chatId: string, message: WhatsAppMessageAPI) \=\> void;

  updateMessageStatusInChat: (chatId: string, messageId: string, status: string, wami?: string | null) \=\> void;

  setChatMode: (chatId: string, mode: ChatMode) \=\> void;

  setIsChatsLoading: (loading: boolean) \=\> void;

  setIsMessagesLoading: (loading: boolean) \=\> void;

  fetchChats: () \=\> Promise\<void\>;

  fetchMessages: (chatId: string) \=\> Promise\<void\>;

  sendHumanMessage: (chatId: string, content: string) \=\> Promise\<boolean\>;

  changeChatMode: (chatId: string, mode: ChatMode) \=\> Promise\<boolean\>;

  // Agent Command Actions

  addCommandHistory: (item: Omit\<CommandHistoryItem, 'id' | 'timestamp'\>) \=\> void;

  clearCommandHistory: () \=\> void;

  sendCommand: (prompt: string) \=\> Promise\<void\>;

  setIsCommandLoading: (loading: boolean) \=\> void;

  setActiveJobId: (jobId: string | null) \=\> void;

}

export const useFusionStore \= create\<FusionState\>()(

  devtools(

    persist(

      (set, get) \=\> ({

        // \--- Initial State \---

        activeView: 'whatsapp',

        authToken: null,

        isAuthenticated: false,

        websocketStatus: 'disconnected',

        chats: \[\],

        activeChatId: null,

        messages: {},

        isChatsLoading: false,

        isMessagesLoading: false,

        chatModes: {},

        commandHistory: \[\],

        isCommandLoading: false,

        activeJobId: null,

        // \--- ACTIONS \---

        // UI

        setActiveView: (view) \=\> set({ activeView: view }),

        flipView: () \=\> set((state) \=\> ({ activeView: state.activeView \=== 'whatsapp' ? 'chatgpt' : 'whatsapp' })),

        // Auth

        setAuthToken: (token) \=\> {

            if (token) { localStorage.setItem('authToken', token); set({ authToken: token, isAuthenticated: true }); }

            else { localStorage.removeItem('authToken'); set({ authToken: null, isAuthenticated: false }); }

        },

        login: async (username, password) \=\> {/\* ... same login logic using apiClient ... \*/

            logger.log(\`\[Store\] Login: ${username}\`); try { const fd \= new URLSearchParams(); fd.append('username', username); fd.append('password', password); const res \= await apiClient.post('/auth/login', fd, { headers: { 'Content-Type': 'application/x-www-form-urlencoded' }}); const tk \= res.data?.access\_token; if (tk) { get().setAuthToken(tk); logger.success(\`\[Store\] Login OK: ${username}\`); return true; } else { throw new Error("No token"); } } catch (e) { logger.error('\[Store\] Login failed:', e); get().setAuthToken(null); return false; }

        },

        logout: () \=\> {/\* ... same logout logic ... \*/

            logger.log('\[Store\] Logging out.'); get().setAuthToken(null); set({ activeChatId: null, chats: \[\], messages: {}, chatModes: {}, commandHistory: \[\], activeJobId: null });

        },

        // WebSocket

        setWebsocketStatus: (status) \=\> set({ websocketStatus: status }),

        // WhatsApp (using Immer for easier nested updates)

        setChats: (chats) \=\> set(produce((draft: FusionState) \=\> {

            const initialModes: ChatModes \= {};

            chats.forEach(chat \=\> { initialModes\[chat.id\] \= chat.mode || 'human'; });

            draft.chats \= chats;

            draft.isChatsLoading \= false;

            // Merge modes carefully, don't overwrite existing ones unnecessarily

            for (const chatId in initialModes) {

                 if (\!(chatId in draft.chatModes)) { // Only set if not already known

                    draft.chatModes\[chatId\] \= initialModes\[chatId\];

                 }

            }

        })),

        setActiveChatId: (chatId) \=\> {

             set({ activeChatId: chatId });

             if (chatId && (\!get().messages\[chatId\] || get().messages\[chatId\].length \=== 0)) {

                 get().fetchMessages(chatId); // Fetch only if needed

             }

        },

        setMessagesForChat: (chatId, messages) \=\> set(produce((draft: FusionState) \=\> {

            draft.messages\[chatId\] \= messages;

            draft.isMessagesLoading \= false;

        })),

        addMessageToChat: (chatId, message) \=\> set(produce((draft: FusionState) \=\> {

            if (\!draft.messages\[chatId\]) draft.messages\[chatId\] \= \[\];

            // Prevent duplicates

            if (\!draft.messages\[chatId\].some(m \=\> m.id \=== message.id)) {

                draft.messages\[chatId\].push(message);

                // Keep sorted by timestamp ascending

                draft.messages\[chatId\].sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime());

                // Update chat list last message timestamp (optional, requires finding chat)

                const chatIndex \= draft.chats.findIndex(c \=\> c.id \=== chatId);

                if (chatIndex \> \-1) {

                     draft.chats\[chatIndex\].last\_message\_ts \= message.timestamp;

                     // Move chat to top maybe? Requires resorting the whole list.

                }

                 logger.debug(\`\[Store\] Added message ${message.id} to chat ${chatId}\`);

            } else {

                logger.debug(\`\[Store\] Message ${message.id} already exists in chat ${chatId}. Skipping add.\`);

            }

        })),

        updateMessageStatusInChat: (chatId, messageId, status, wami) \=\> set(produce((draft: FusionState) \=\> {

            if (\!draft.messages\[chatId\]) return; // No messages for this chat yet

            let found \= false;

            draft.messages\[chatId\] \= draft.messages\[chatId\].map(msg \=\> {

                if (msg.id \=== messageId || (wami && msg.official\_wami \=== wami)) { // Match internal ID or official WAMI

                    found \= true;

                    const currentStatusOrder \= \['pending\_queue', 'pending\_send', 'sent', 'delivered', 'read', 'failed\_send', 'failed\_system'\];

                    const oldIndex \= currentStatusOrder.indexOf(msg.status || ''); const newIndex \= currentStatusOrder.indexOf(status);

                    // Update only if new status is 'later' or a failure state

                    if (newIndex \>= oldIndex || status.startsWith('failed')) {

                        return { ...msg, status: status, official\_wami: wami || msg.official\_wami }; // Update status and official WAMI if provided

                    }

                }

                return msg;

            });

            if (\!found) logger.warn(\`\[Store\] Msg ID ${messageId} (WAMI:${wami}) not found for status update in chat ${chatId}.\`);

        })),

        setChatMode: (chatId, mode) \=\> set(produce((draft: FusionState) \=\> {

            draft.chatModes\[chatId\] \= mode;

            const chatIndex \= draft.chats.findIndex(c \=\> c.id \=== chatId);

            if (chatIndex \> \-1) draft.chats\[chatIndex\].mode \= mode;

             logger.info(\`\[Store\] Updated local mode for chat ${chatId} to ${mode}\`);

        })),

        setIsChatsLoading: (loading) \=\> set({ isChatsLoading: loading }),

        setIsMessagesLoading: (loading) \=\> set({ isMessagesLoading: loading }),

        fetchChats: async () \=\> { /\* ... same api call logic ... \*/

            const { setIsChatsLoading, setChats } \= get(); if (get().isChatsLoading) return; setIsChatsLoading(true); logger.log('\[Store\] Fetching chats...'); try { const response \= await apiClient.get\<WhatsAppChatAPI\[\]\>('/whatsapp/chats?limit=100'); const sortedChats \= response.data.sort((a, b) \=\> { const tsA \= a.last\_interaction\_at ? new Date(a.last\_interaction\_at).getTime() : (a.last\_message\_ts ? new Date(a.last\_message\_ts).getTime() : 0); const tsB \= b.last\_interaction\_at ? new Date(b.last\_interaction\_at).getTime() : (b.last\_message\_ts ? new Date(b.last\_message\_ts).getTime() : 0); return tsB \- tsA; }); setChats(sortedChats); logger.success('\[Store\] Chats fetched.'); } catch (error) { logger.error('\[Store\] Failed fetch chats:', error); set({ isChatsLoading: false }); }

        },

        fetchMessages: async (chatId: string) \=\> { /\* ... same api call logic ... \*/

            if (\!chatId || get().isMessagesLoading) return; const { setIsMessagesLoading, setMessagesForChat } \= get(); setIsMessagesLoading(true); logger.log(\`\[Store\] Fetching messages for chat ${chatId}...\`); try { const response \= await apiClient.get\<WhatsAppMessageAPI\[\]\>(\`/whatsapp/chats/${chatId}/messages?limit=50\`); const sortedMessages \= response.data.sort((a, b) \=\> new Date(a.timestamp).getTime() \- new Date(b.timestamp).getTime()); setMessagesForChat(chatId, sortedMessages); logger.success(\`\[Store\] Messages fetched for ${chatId}.\`); } catch (error) { logger.error(\`\[Store\] Failed fetch messages for ${chatId}:\`, error); set({ isMessagesLoading: false }); }

        },

        sendHumanMessage: async (chatId: string, content: string): Promise\<boolean\> \=\> { /\* ... same api call logic ... \*/

            if (\!chatId || \!content) return false; logger.log(\`\[Store\] Sending human msg to chat ${chatId}...\`); try { const recipientWaId \= chatId.replace(/\\D/g, ''); if (\!recipientWaId) throw new Error("Invalid chat ID"); const payload \= { recipient\_wa\_id: recipientWaId, content: content, type: 'text' }; const response \= await apiClient.post\<SendMessageResponse\>('/whatsapp/send', payload); logger.success(\`\[Store\] Send msg API call OK. Internal ID: ${response.data?.internal\_message\_id}\`); return true; } catch (error: any) { logger.error(\`\[Store\] Failed send human message for chat ${chatId}:\`, error); return false; }

        },

        changeChatMode: async (chatId: string, mode: ChatMode): Promise\<boolean\> \=\> { /\* ... same api call logic, relies on WS for state update now ... \*/

              if (\!chatId) return false; logger.log(\`\[Store\] API Call: Setting mode to ${mode} for chat ${chatId}...\`); try { const response \= await apiClient.post\<ChatModeResponse\>(\`/whatsapp/chats/${chatId}/mode\`, { mode }); if (response.data?.status \=== 'updated' || response.data?.status \=== 'no\_change') { logger.success(\`\[Store\] API call to set mode for chat ${chatId} to ${mode} succeeded. State update via WS.\`); return true; } else { throw new Error(response.data?.details || "Failed API status"); } } catch (error: any) { logger.error(\`\[Store\] API call failed change mode for chat ${chatId}:\`, error); return false; }

        },

        // Agent Command Actions

        addCommandHistory: (item) \=\> set(produce((draft: FusionState) \=\> {

            draft.commandHistory.push({

                id: \`cmd\_${item.role}\_${Date.now()}\_${Math.random()}\`,

                timestamp: Date.now(),

                ...item

            });

        })),

        clearCommandHistory: () \=\> set({ commandHistory: \[\], activeJobId: null }),

        setIsCommandLoading: (loading) \=\> set({ isCommandLoading: loading }),

        setActiveJobId: (jobId) \=\> set({ activeJobId: jobId }),

        sendCommand: async (prompt) \=\> {

            const { setIsCommandLoading, addCommandHistory, setActiveJobId } \= get();

            if (\!prompt || get().isCommandLoading) return;

            setIsCommandLoading(true);

            setActiveJobId(null); // Clear previous job ID

            addCommandHistory({ type: 'prompt', role: 'user', text: prompt });

            try {

                logger.log(\`\[Store\] Sending command: ${prompt}\`);

                const response \= await apiClient.post\<AgentCommandResponse\>('/command', { prompt });

                const data \= response.data;

                logger.log('\[Store\] Command response received:', data);

                addCommandHistory({

                    type: 'response',

                    role: data.status \=== 'failed' ? 'error' : 'assistant',

                    text: data.message,

                    jobId: data.job\_id,

                    details: data.details,

                    status: data.status

                });

                if (data.job\_id && (data.status \=== 'accepted' || data.status \=== 'executing')) {

                    setActiveJobId(data.job\_id);

                    // TODO: Start polling or rely on WS for updates for this job ID

                }

            } catch (error: any) {

                logger.error("\[Store\] Failed to send command:", error);

                addCommandHistory({ type: 'error', role: 'error', text: \`Error: ${error?.detail || error?.message || 'Failed request'}\` });

            } finally {

                setIsCommandLoading(false);

            }

        },

      }),

      {

        name: 'fusion-app-store',

        storage: createJSONStorage(() \=\> localStorage), // Use localStorage

        partialize: (state) \=\> ({ // Only persist these parts

            activeView: state.activeView,

            authToken: state.authToken,

            isAuthenticated: state.isAuthenticated,

            activeChatId: state.activeChatId, // Persist last viewed chat

            chatModes: state.chatModes, // Persist known chat modes

        }),

      }

    )

  )

);

// \--- Selectors \---

// (Keep existing selectors: useActiveChatMessages, useActiveChat, useChatMode, useIsAuthenticated)

// Add selector for command history

export const useCommandHistory \= () \=\> useFusionStore(state \=\> state.commandHistory);

\`\`\`

\*Self-Correction:\* Added \`persist\` middleware from Zustand. Added agent command state (\`commandHistory\`, \`isCommandLoading\`, \`activeJobId\`) and actions (\`addCommandHistory\`, \`clearCommandHistory\`, \`sendCommand\`). Improved WhatsApp state updates using Immer and added sorting/duplicate checks. Persisted relevant state slices. Split API call actions from pure state setters. Added explicit \`isAuthenticated\` state.

\---

\*\*2. Update \`WhatsAppView.tsx\`\*\*

\*   Implement the UI logic for the mode toggle button and indicator.

\*   Use the refined \`MessageBubble\` to show agent messages.

\`\`\`typescript

// fusion\_app/src/components/WhatsAppView.tsx

'use client';

import React, { useState, useEffect, useRef, useCallback } from 'react';

import {

    useFusionStore,

    useActiveChatMessages,

    useActiveChat,

    useChatMode

} from '@/store/useFusionStore';

import type { WhatsAppChatAPI, WhatsAppMessageAPI, ChatMode } from '@/store/useFusionStore'; // Import ChatMode

import { logger } from '@/utils/logger';

import { UserCircleIcon, Cog6ToothIcon, UserGroupIcon, PaperAirplaneIcon, ClockIcon, CheckIcon, CheckBadgeIcon, ArrowPathIcon, CpuChipIcon, UserIcon as UserIconSolid, MagnifyingGlassIcon, EllipsisVerticalIcon } from '@heroicons/react/24/outline';

import { shallow } from 'zustand/shallow';

// \--- Chat List Component \---

const ChatList \= React.memo(() \=\> { /\* ... no changes ... \*/

    const { chats, activeChatId, setActiveChatId, isChatsLoading, fetchChats } \= useFusionStore(state \=\> ({ chats: state.chats, activeChatId: state.activeChatId, setActiveChatId: state.setActiveChatId, isChatsLoading: state.isChatsLoading, fetchChats: state.fetchChats }), shallow);

    useEffect(() \=\> { if (chats.length \=== 0 && \!isChatsLoading) { fetchChats(); } }, \[fetchChats, chats.length, isChatsLoading\]);

    if (isChatsLoading && chats.length \=== 0\) { return \<div className="p-4 text-center text-wa-text-secondary animate-pulse"\>Loading...\</div\>; }

    if (\!chats.length && \!isChatsLoading) { return \<div className="p-4 text-center text-wa-text-secondary"\>No chats.\</div\>; }

    return ( \<nav className="overflow-y-auto border-r border-wa-header flex-grow scrollbar-thin scrollbar-thumb-gray-600"\> \<div className="p-2 border-b border-wa-header"\> \<button onClick={fetchChats} disabled={isChatsLoading} className="w-full text-xs p-1 bg-gray-700 hover:bg-gray-600 rounded disabled:opacity-50 flex items-center justify-center text-gray-300"\> \<ArrowPathIcon className={\`w-3 h-3 mr-1 ${isChatsLoading ? 'animate-spin' : ''}\`} /\> Refresh \</button\> \</div\> {chats.map((chat) \=\> ( \<button key={chat.id} onClick={() \=\> setActiveChatId(chat.id)} className={\`w-full flex items-center px-3 py-3 text-left hover:bg-wa-header transition-colors duration-150 ${activeChatId \=== chat.id ? 'bg-wa-header' : ''}\`} aria-current={activeChatId \=== chat.id ? 'page' : undefined}\> \<div className="flex-shrink-0 mr-3"\> \<UserCircleIcon className="w-10 h-10 text-gray-500" /\> \</div\> \<div className="flex-grow overflow-hidden"\> \<h3 className="font-semibold truncate text-wa-text-primary"\>{chat.contact\_name || chat.id}\</h3\> \<p className="text-xs text-wa-text-secondary truncate"\> {chat.mode \=== 'agent' ? \<span className="font-bold text-sky-400"\>\[Agent\]\</span\> : ''} Last msg...\</p\> \</div\> \<div className="flex flex-col items-end ml-2 text-xs text-wa-text-secondary flex-shrink-0"\> \<span\>{chat.last\_message\_ts ? new Date(chat.last\_message\_ts).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' }) : ''}\</span\> {chat.unread\_count && chat.unread\_count \> 0 ? ( \<span className="mt-1 px-1.5 py-0.5 bg-green-500 text-white rounded-full text-\[10px\] font-bold"\>{chat.unread\_count}\</span\>) : null} \</div\> \</button\> ))} \</nav\> );

});

ChatList.displayName \= 'ChatList';

// \--- Message Bubble Component \---

const MessageBubble \= React.memo(({ msg }: { msg: WhatsAppMessageAPI }) \=\> {

    // (Updated to show agent/employee labels clearly)

    const isAgent \= msg.sender\_id \=== 'agent';

    const isEmployee \= msg.sender\_id?.startsWith('employee:');

    const isMe \= isAgent || isEmployee; // Sent by us (agent or employee)

    const alignment \= isMe ? 'justify-end' : 'justify-start';

    const bgColor \= isMe ? (isAgent ? 'bg-sky-800/90' : 'bg-wa-bubble-me') : 'bg-wa-bubble-them';

    const renderStatusIcon \= () \=\> { /\* ... same status icon logic ... \*/

         if (\!isMe || isAgent) return null; switch (msg.status) { case 'pending\_queue': return \<ClockIcon className="w-3 h-3 text-gray-400" title="Queued" /\>; case 'pending\_send': return \<PaperAirplaneIcon className="w-3 h-3 text-gray-400 transform \-rotate-45" title="Sending..." /\>; case 'sent': return \<CheckIcon className="w-4 h-4 text-gray-400" title="Sent" /\>; case 'delivered': return \<CheckBadgeIcon className="w-4 h-4 text-gray-400" title="Delivered" /\>; case 'read': return \<CheckBadgeIcon className="w-4 h-4 text-sky-400" title="Read" /\>; case 'failed\_send': case 'failed\_system': return \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className="w-4 h-4 text-red-400" title={\`Failed: ${msg.status}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="M12 9v3.75m9-.75a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-9 3.75h.008v.008H12v-.008Z" /\>\</svg\>; default: return null; }

    };

     return (

          \<div className={\`flex ${alignment} mb-1.5 group max-w-full\`}\> {/\* Allow full width \*/}

              \<div className={\`relative max-w-\[75%\] min-w-\[80px\] py-1.5 px-3 rounded-lg shadow-md ${bgColor}\`}\> {/\* Ensure min width \*/}

                  {/\* Sender Label \*/}

                  {isAgent && ( \<div className="flex items-center text-\[10px\] font-bold text-sky-300 opacity-80 mb-0.5"\> \<CpuChipIcon className="w-3 h-3 mr-1" /\> Agent \</div\> )}

                  {isEmployee && ( \<div className="flex items-center text-\[10px\] font-bold text-green-300 opacity-70 mb-0.5"\> \<UserIconSolid className="w-3 h-3 mr-1" /\> Employee {/\* Show employee name if available: {msg.sender\_id.split(':')\[1\]} \*/} \</div\> )}

                  {\!isMe && msg.metadata?.contact\_name && ( \<div className="text-\[10px\] font-bold text-yellow-300 opacity-70 mb-0.5"\>{msg.metadata.contact\_name}\</div\> )}

                  \<p className={\`text-sm whitespace-pre-wrap break-words ${isAgent ? 'opacity-95': ''}\`}\>{msg.content}\</p\>

                  {/\* Timestamp and Status \*/}

                  \<div className={\`text-\[10px\] opacity-60 mt-1 flex items-center space-x-1 ${isMe ? 'justify-end' : 'justify-start'}\`}\>

                     \<span\>{new Date(msg.timestamp).toLocaleTimeString(\[\], { hour: '2-digit', minute: '2-digit' })}\</span\>

                     {renderStatusIcon()}

                  \</div\>

              \</div\>

          \</div\>

     );

});

MessageBubble.displayName \= 'MessageBubble';

// \--- Message Input Component \---

const MessageInput \= React.memo(({ chatId }: { chatId: string | null }) \=\> {

    // (Uses useChatMode hook now)

    const \[inputValue, setInputValue\] \= useState('');

    const \[isSending, setIsSending\] \= useState(false);

    const sendHumanMessage \= useFusionStore(state \=\> state.sendHumanMessage);

    const currentMode \= useChatMode(chatId); // Get mode for this specific chat

    const disabled \= currentMode \=== 'agent' || isSending || \!chatId;

    const handleSend \= async (e?: React.FormEvent) \=\> { /\* ... same send logic calling sendHumanMessage ... \*/

        e?.preventDefault(); const textToSend \= inputValue.trim(); if (\!textToSend || \!chatId || disabled) return; setIsSending(true); const success \= await sendHumanMessage(chatId, textToSend); if (success) { setInputValue(''); } else { alert('Failed to send message.'); } setIsSending(false);

    };

    return ( \<footer className="bg-wa-input p-2 flex items-center flex-shrink-0 border-t border-wa-header"\> {/\* Icons \*/} \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className={\`w-6 h-6 mx-2 ${disabled ? 'text-gray-600 cursor-not-allowed' : 'text-wa-icon hover:text-wa-text-primary cursor-pointer'}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="M15.182 15.182a4.5 4.5 0 0 1-6.364 0M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM9.75 9.75c0 .414-.168.75-.375.75S9 10.164 9 9.75 9.168 9 9.375 9s.375.336.375.75Zm+4.5 0c0 .414-.168.75-.375.75S13.5 10.164 13.5 9.75s.168-.75.375-.75.375.336.375.75Z" /\>\</svg\> \<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={1.5} stroke="currentColor" className={\`w-6 h-6 mr-2 transform \-rotate-45 ${disabled ? 'text-gray-600 cursor-not-allowed' : 'text-wa-icon hover:text-wa-text-primary cursor-pointer'}\`}\>\<path strokeLinecap="round" strokeLinejoin="round" d="m18.375 12.739-7.693 7.693a4.5 4.5 0 0 1-6.364-6.364l10.94-10.94A3 3 0 1 1 19.5 7.372L8.552 18.32m.009-.01-.01.01m5.699-9.941-7.687 7.687a1.5 1.5 0 0 0 2.122 2.122l7.687-7.687-2.122-2.122Z" /\>\</svg\> \<form onSubmit={handleSend} className="flex-grow flex items-center"\> \<input type="text" value={inputValue} onChange={(e) \=\> setInputValue(e.target.value)} placeholder={currentMode \=== 'agent' ? "Agent is handling this chat..." : "Type a message"} disabled={disabled} className="flex-grow px-4 py-2 rounded-full bg-wa-input-field text-wa-text-primary focus:outline-none border border-transparent placeholder-wa-text-secondary disabled:opacity-60 disabled:cursor-not-allowed" aria-label="Message input" /\> \<button type="submit" disabled={disabled || \!inputValue.trim()} className="ml-3 p-2 text-wa-icon hover:text-wa-text-primary disabled:opacity-50 disabled:cursor-not-allowed" aria-label="Send message"\> {isSending ? \<ArrowPathIcon className="w-6 h-6 animate-spin"/\> : \<PaperAirplaneIcon className="w-6 h-6 /\>} \</button\> \</form\> \</footer\> );

});

MessageInput.displayName \= 'MessageInput';

// \--- Main WhatsApp View Component \---

export const WhatsAppView \= () \=\> {

    // (Uses updated selectors and includes mode toggle logic)

    const { activeChatId, fetchMessages, isMessagesLoading } \= useFusionStore(state \=\> ({ activeChatId: state.activeChatId, fetchMessages: state.fetchMessages, isMessagesLoading: state.isMessagesLoading }), shallow);

    const messages \= useActiveChatMessages();

    const activeChat \= useActiveChat();

    const currentMode \= useChatMode(activeChatId); // Get mode for the ACTIVE chat

    const changeChatMode \= useFusionStore(state \=\> state.changeChatMode);

    const \[isChangingMode, setIsChangingMode\] \= useState(false);

    const messagesEndRef \= useRef\<HTMLDivElement\>(null);

    // Fetch messages effect

    useEffect(() \=\> { if (activeChatId) { logger.log(\`\[WhatsAppView\] Active chat: ${activeChatId}. Fetching...\`); fetchMessages(activeChatId); } }, \[activeChatId, fetchMessages\]);

    // Scroll effect

    useEffect(() \=\> { const t \= setTimeout(() \=\> { messagesEndRef.current?.scrollIntoView({ behavior: "smooth" }); }, 100); return () \=\> clearTimeout(t); }, \[messages\]);

    const handleModeToggle \= async () \=\> { /\* ... same toggle logic ... \*/

        if (\!activeChatId || isChangingMode) return; const newMode \= currentMode \=== 'human' ? 'agent' : 'human'; setIsChangingMode(true); logger.log(\`\[WhatsAppView\] Requesting mode change to ${newMode} for chat ${activeChatId}\`); const success \= await changeChatMode(activeChatId, newMode); if (\!success) { alert(\`Failed to switch mode to ${newMode}.\`); } setIsChangingMode(false);

    };

    return (

        \<div className="flex h-full bg-wa-bg text-wa-text-primary"\>

            \<aside className="w-1/3 min-w-\[300px\] max-w-\[400px\] flex flex-col bg-wa-bg border-r border-wa-header"\> {/\* Sidebar \*/}

                \<header className="bg-wa-header p-3 h-\[60px\] flex items-center flex-shrink-0 border-b border-gray-700"\> \<h2 className="text-lg font-semibold"\>WhatsApp Chats\</h2\> \</header\>

                \<ChatList /\>

            \</aside\>

            \<section className="flex-grow flex flex-col bg-wa-chat-bg"\> {/\* Main Area \*/}

                {\!activeChatId ? ( \<div className="flex-grow flex items-center justify-center text-wa-text-secondary text-center px-10"\> \<div\> \<UserGroupIcon className="w-20 h-20 mx-auto text-gray-600 mb-4" /\> \<p\>Select a chat\</p\> \</div\> \</div\>

                ) : (

                    \<div className="flex flex-col h-full overflow-hidden"\>

                        {/\* Chat Header \*/}

                        \<header className="bg-wa-header p-3 flex items-center shadow z-10 flex-shrink-0 h-\[60px\] border-b border-gray-700"\>

                            \<div className="flex-grow flex items-center overflow-hidden"\> {/\* Contact Info \*/}

                                 \<UserCircleIcon className="w-8 h-8 text-gray-500 mr-3 flex-shrink-0" /\>

                                 \<div className="overflow-hidden"\>

                                     \<h2 className="font-semibold truncate"\>{activeChat?.contact\_name || activeChatId}\</h2\>

                                     \<div className="text-xs flex items-center cursor-default" title={\`Current mode: ${currentMode}\`}\>

                                         \<span className={\`mr-1.5 w-2 h-2 rounded-full inline-block ${currentMode \=== 'agent' ? 'bg-sky-400 animate-pulse' : 'bg-green-400'}\`}\>\</span\>

                                         {currentMode \=== 'agent' ? 'Agent Active' : 'Human Mode'}

                                     \</div\>

                                 \</div\>

                            \</div\>

                             \<div className="flex items-center space-x-2 ml-auto"\> {/\* Actions \*/}

                                 \<button onClick={handleModeToggle} disabled={isChangingMode} className={\`p-1.5 rounded-full transition-colors ${isChangingMode ? 'opacity-50 cursor-not-allowed' : 'hover:bg-gray-700'}\`} title={\`Switch to ${currentMode \=== 'human' ? 'Agent' : 'Human'} Mode\`}\>

                                     {isChangingMode ? \<ArrowPathIcon className="w-6 h-6 text-wa-icon animate-spin" /\> : \<Cog6ToothIcon className={\`w-6 h-6 transition-colors ${currentMode \=== 'agent' ? 'text-sky-400' : 'text-wa-icon'}\`} /\>}

                                 \</button\>

                                \<button className="p-1.5 text-wa-icon hover:text-wa-text-primary rounded-full hover:bg-gray-700" title="Search"\> \<MagnifyingGlassIcon className="w-6 h-6"/\> \</button\>

                                \<button className="p-1.5 text-wa-icon hover:text-wa-text-primary rounded-full hover:bg-gray-700" title="More"\> \<EllipsisVerticalIcon className="w-6 h-6"/\> \</button\>

                            \</div\>

                        \</header\>

                        {/\* Message List \*/}

                        \<main className="flex-grow overflow-y-auto p-4 scrollbar-thin scrollbar-thumb-gray-600 scrollbar-track-transparent"\>

                            {isMessagesLoading ? ( \<div className="text-center py-10 text-wa-text-secondary animate-pulse"\>Loading...\</div\> )

                             : messages.length \=== 0 ? ( \<div className="text-center py-10 text-wa-text-secondary"\>No messages.\</div\> )

                             : ( messages.map((msg) \=\> \<MessageBubble key={msg.id} msg={msg} /\>) )}

                            \<div ref={messagesEndRef} className="h-1" /\>

                        \</main\>

                        {/\* Message Input \*/}

                         \<MessageInput chatId={activeChatId} /\>

                    \</div\>

                )}

            \</section\>

        \</div\>

    );

};

\`\`\`

\---

\*\*3. Update \`ChatGPTView.tsx\`\*\*

\*   Use the Zustand action \`sendCommand\`.

\*   Display history from \`useCommandHistory\`.

\`\`\`typescript

// fusion\_app/src/components/ChatGPTView.tsx

'use client';

import React, { useState, useEffect, useRef, useCallback } from 'react';

import { motion } from 'framer-motion';

import { useFusionStore, useCommandHistory } from '@/store/useFusionStore'; // Import store actions/selectors

import { logger } from '@/utils/logger';

import type { CommandResponse } from '@/types/command';

import { UserIcon as UserIconOutline, PaperAirplaneIcon, ArrowPathIcon } from '@heroicons/react/24/outline';

import { CpuChipIcon, CheckCircleIcon, ExclamationTriangleIcon, InformationCircleIcon, TrashIcon } from '@heroicons/react/24/solid';

import ReactMarkdown from 'react-markdown'; // For rendering potential markdown in responses

import remarkGfm from 'remark-gfm'; // Github Flavored Markdown

// \--- Voice Orb Component \---

const VoiceOrbNoir \= () \=\> ( /\* ... same as before ... \*/

    \<motion.div initial={{ scale: 1, opacity: 0.6 }} animate={{ scale: \[1, 1.1, 1\], opacity: \[0.6, 0.8, 0.6\] }} transition={{ duration: 3, repeat: Infinity, ease: "easeInOut" }} className="absolute bottom-16 left-5 md:bottom-20 md:left-10 w-16 h-16 md:w-20 md:h-20 rounded-full bg-gradient-radial from-noir-accent to-blue-900/30 shadow-\[0\_0\_15px\_theme('colors.noir-accent'),\_0\_0\_25px\_rgba(0,240,255,0.4)\] opacity-60 \-z-10" aria-hidden="true" /\>

);

// \--- Message Display Component \---

interface DisplayMessageGPT { id: string; text: string; role: 'user' | 'assistant' | 'system' | 'error'; timestamp: number; jobId?: string | null; details?: Record\<string, any\> | null; status?: string; }

const GptMessageBubble \= React.memo(({ turn }: { turn: DisplayMessageGPT }) \=\> { /\* ... same as before, maybe add Markdown rendering ... \*/

    const getRoleIcon \= () \=\> { switch(turn.role) { case 'user': return \<UserIconOutline className="w-4 h-4 text-sky-300" /\>; case 'assistant': return \<CpuChipIcon className="w-4 h-4 text-sky-400" /\>; case 'error': return \<ExclamationTriangleIcon className="w-4 h-4 text-red-400" /\>; case 'system': return \<InformationCircleIcon className="w-4 h-4 text-gray-500" /\>; default: return null; } };

    const bgColor \= turn.role \=== 'user' ? 'bg-sky-900/70' : turn.role \=== 'assistant' ? 'bg-gray-800/80' : turn.role \=== 'error' ? 'bg-red-800/60 text-red-200' : 'bg-gray-900/50 text-gray-500 italic';

    return (

         \<div className={\`flex items-start space-x-3 ${turn.role \=== 'user' ? 'justify-end' : 'justify-start'}\`}\>

            {turn.role \!== 'user' && ( \<div className="flex-shrink-0 w-6 h-6 rounded-full flex items-center justify-center bg-gray-700 mt-1"\>{getRoleIcon()}\</div\> )}

             \<div className={\`max-w-\[85%\] py-2 px-4 rounded-md whitespace-pre-wrap shadow-md ${bgColor}\`}\>

                 {turn.role \!== 'user' && \<div className="text-\[10px\] font-bold opacity-70 mb-1 uppercase"\>{turn.role}\</div\>}

                 {/\* Render text using ReactMarkdown \*/}

                 \<div className="text-sm prose prose-invert prose-sm max-w-none prose-p:my-1 prose-code:before:content-none prose-code:after:content-none prose-code:bg-black/30 prose-code:px-1 prose-code:py-0.5 prose-code:rounded prose-code:font-normal"\>

                      \<ReactMarkdown remarkPlugins={\[remarkGfm\]}\>{turn.text}\</ReactMarkdown\>

                 \</div\>

                  {(turn.jobId || turn.status || turn.details) && (

                      \<div className="mt-2 pt-1 border-t border-gray-600/50 text-xs opacity-80 space-y-1"\>

                          {turn.status && \<div className="flex items-center"\>\<span className="font-semibold mr-1"\>Status:\</span\> {turn.status} {turn.status \=== 'executing' && \<ArrowPathIcon className="w-3 h-3 ml-1 animate-spin"/\>} {turn.status \=== 'completed' && \<CheckCircleIcon className="w-3 h-3 ml-1 text-green-400"/\>}\</div\>}

                          {turn.jobId && \<div\>\<span className="font-semibold mr-1"\>Job ID:\</span\> \<code className="text-xs bg-black/30 px-1 rounded"\>{turn.jobId}\</code\>\</div\>}

                          {turn.details && \<div className="mt-1"\>\<span className="font-semibold"\>Details:\</span\> \<pre className="text-\[11px\] bg-black/20 p-1.5 rounded overflow-x-auto max-h-40 scrollbar-thin scrollbar-thumb-gray-600"\>{JSON.stringify(turn.details, null, 2)}\</pre\>\</div\>}

                      \</div\>

                  )}

             \</div\>

              {turn.role \=== 'user' && ( \<div className="flex-shrink-0 w-6 h-6 rounded-full flex items-center justify-center bg-sky-800 mt-1"\>\<UserIconOutline className="w-4 h-4 text-sky-300" /\>\</div\> )}

         \</div\>

    );

});

GptMessageBubble.displayName \= 'GptMessageBubble';

// \--- Main ChatGPT View Component \---

export const ChatGPTView \= () \=\> {

    const commandHistory \= useCommandHistory(); // Use selector for history

    const { sendCommand, isCommandLoading, clearCommandHistory } \= useFusionStore(state \=\> ({

        sendCommand: state.sendCommand,

        isCommandLoading: state.isCommandLoading,

        clearCommandHistory: state.clearCommandHistory

    }), shallow); // Get actions/state from store

    const \[inputValue, setInputValue\] \= useState('');

    const messagesEndRef \= useRef\<HTMLDivElement\>(null);

    const scrollToBottom \= () \=\> { messagesEndRef.current?.scrollIntoView({ behavior: "smooth" }); };

    useEffect(scrollToBottom, \[commandHistory\]); // Scroll when history changes

    const handleSendMessage \= useCallback(async (e?: React.FormEvent) \=\> {

        e?.preventDefault();

        const prompt \= inputValue.trim();

        if (\!prompt || isCommandLoading) return;

        setInputValue(''); // Clear input immediately

        await sendCommand(prompt); // Call store action to handle API call and state updates

    }, \[inputValue, isCommandLoading, sendCommand\]);

    return (

        \<div className="flex flex-col h-full bg-noir-bg text-noir-text font-mono overflow-hidden"\>

            {/\* Header with Clear Button \*/}

            \<header className="p-3 border-b border-noir-border text-center flex-shrink-0 flex justify-between items-center"\>

                 \<span className="w-10"\>\</span\> {/\* Spacer \*/}

                 \<h2 className="text-sm uppercase tracking-widest text-gray-400"\>PromptOS Agent Interface\</h2\>

                 \<button

                     onClick={clearCommandHistory}

                     title="Clear History"

                     className="p-1 text-gray-500 hover:text-red-400 disabled:opacity-50"

                     disabled={commandHistory.length \=== 0 || isCommandLoading}

                 \>

                     \<TrashIcon className="w-5 h-5" /\>

                 \</button\>

            \</header\>

            {/\* Message List \*/}

            \<main className="flex-grow overflow-y-auto p-4 space-y-4 relative scrollbar-thin scrollbar-thumb-gray-700 scrollbar-track-transparent"\>

                 \<VoiceOrbNoir /\>

                 {commandHistory.length \=== 0 && ( \<div className="text-center text-gray-500 pt-10"\>Enter a command for PromptOS.\</div\> )}

                 {commandHistory.map((turn) \=\> \<GptMessageBubble key={turn.id} turn={turn} /\>)}

                 \<div ref={messagesEndRef} className="h-1" /\>

            \</main\>

             {/\* Input Area \*/}

             \<footer className="p-3 bg-noir-bg border-t border-noir-border flex-shrink-0"\>

                \<form onSubmit={handleSendMessage} className="flex items-center space-x-2"\>

                    \<textarea

                        value={inputValue}

                        onChange={(e) \=\> setInputValue(e.target.value)}

                        placeholder="Enter command..."

                        disabled={isCommandLoading} // Use store loading state

                        rows={1}

                        className="flex-grow px-4 py-2 rounded-md bg-noir-input-bg text-noir-text focus:outline-none focus:ring-2 focus:ring-noir-accent border border-noir-border placeholder-gray-500 disabled:opacity-50 resize-none scrollbar-thin scrollbar-thumb-gray-600"

                        onKeyDown={(e) \=\> { if (e.key \=== 'Enter' && \!e.shiftKey) { e.preventDefault(); handleSendMessage(); } e.currentTarget.style.height \= 'auto'; e.currentTarget.style.height \= \`${Math.min(e.currentTarget.scrollHeight, 150)}px\`; }}

                        style={{ maxHeight: '150px' }} aria-label="Command Input"

                    /\>

                    \<button

                        type="submit"

                        disabled={isCommandLoading || \!inputValue.trim()} // Use store loading state

                        className="px-4 py-2 bg-noir-input-bg text-noir-accent rounded-md border border-noir-border hover:border-noir-accent focus:outline-none focus:ring-2 focus:ring-noir-accent disabled:opacity-50 disabled:cursor-not-allowed self-end"

                        aria-label="Send Command"

                    \>

                        {isCommandLoading ? \<ArrowPathIcon className="w-5 h-5 animate-spin" /\> : \<PaperAirplaneIcon className="w-5 h-5" /\>}

                    \</button\>

                \</form\>

             \</footer\>

        \</div\>

    );

};

\`\`\`

\---

\*\*Summary of Frontend Phase 2 Changes:\*\*

\*   \*\*Zustand Store:\*\* Enhanced to handle command history and loading states via new actions like \`sendCommand\`, \`addCommandHistory\`. Persistence added. Auth logic included. WhatsApp actions refined.

\*   \*\*WhatsAppView:\*\*

    \*   UI now includes a button (\`Cog6ToothIcon\`) in the header to toggle between 'human' and 'agent' modes for the active chat.

    \*   Calls the \`changeChatMode\` action from the store when the toggle is clicked.

    \*   Uses the \`useChatMode\` selector to get the current mode for the active chat and disables the \`MessageInput\` accordingly.

    \*   \`MessageBubble\` visually distinguishes messages sent by the 'agent'.

\*   \*\*ChatGPTView:\*\*

    \*   Uses the \`sendCommand\` action from the Zustand store to send prompts to the backend \`/command\` endpoint.

    \*   Uses the \`useCommandHistory\` selector to get and display the conversation history from the store.

    \*   Uses the \`isCommandLoading\` state from the store to disable the input/button during processing.

    \*   Displays detailed results including status, job ID, and details from the backend response.

    \*   Added \`react-markdown\` for potentially richer text formatting from the agent.

    \*   Added a "Clear History" button.

\*   \*\*Authentication:\*\* Integrated basic login flow into \`App.tsx\` and store. \`apiClient\` automatically adds the token.

With these changes, the frontend is now equipped to interact with the backend's Phase 2 features, allowing users to switch chat modes and execute agent commands. The next crucial step is testing this entire flow end-to-end.

Alright, let's "test the hack out of it"\! Since I can't \*actually\* run the code and interact with live APIs or databases, we'll perform a thorough \*\*code review and simulated walkthrough\*\* of the key Phase 1 and Phase 2 flows, looking for potential issues, missing pieces, and areas for improvement.

\*\*Testing Goals:\*\*

1\.  \*\*Core Communication:\*\* Does data flow correctly from Frontend \-\> Backend API \-\> Celery \-\> Backend Service \-\> WebSocket \-\> Frontend?

2\.  \*\*WhatsApp Human Flow:\*\* Can a user log in, see chats, select one, see messages, send a message, and see it appear (via WS) along with status updates?

3\.  \*\*Agent Command Flow:\*\* Can a user send a command from ChatGPTView, have it processed by the agent task (stubbed action), and see the result?

4\.  \*\*Agent WhatsApp Flow:\*\* Can a user switch a chat to 'agent' mode? Does an incoming message correctly trigger the \*agent\* processing task (even if the AI call is mocked for now)? Is the agent's (mock) response sent back and displayed?

5\.  \*\*State Management:\*\* Does Zustand correctly reflect the state changes from API calls and WebSocket events?

6\.  \*\*Authentication/Authorization:\*\* Are endpoints protected correctly? Is auth state handled?

7\.  \*\*Error Handling:\*\* Are potential errors caught and logged reasonably?

\---

\*\*Simulated Walkthrough & Code Review:\*\*

\*\*Flow 1: Initial Load & Login\*\*

1\.  \*\*Frontend (\`App.tsx\`):\*\* Loads, checks \`localStorage\` via Zustand \`persist\`. Finds no token. \`isAuthenticated\` is false.

2\.  \*\*Frontend (\`Login.tsx\`):\*\* Renders login form. User enters \`testuser\`/\`testpassword\`. Clicks Login.

3\.  \*\*Frontend (\`useFusionStore.ts\` \- \`login\` action):\*\* Makes \`POST /api/v1/auth/login\` call via \`apiClient\` with form data.

4\.  \*\*Backend (\`auth.py\` \- \`/login\`):\*\* Receives request. Verifies mock credentials against \`settings\`. Creates JWT using \`security.create\_access\_token\`. Returns \`Token\` model.

5\.  \*\*Frontend (\`useFusionStore.ts\` \- \`login\` action):\*\* Receives token. Calls \`setAuthToken\`.

6\.  \*\*Frontend (\`useFusionStore.ts\` \- \`setAuthToken\`):\*\* Stores token in \`localStorage\` (via persist), updates \`authToken\` and \`isAuthenticated\` state to true.

7\.  \*\*Frontend (\`App.tsx\`):\*\* Re-renders due to \`isAuthenticated\` change. Now renders \`\<FusionShell /\>\`.

8\.  \*\*Frontend (\`FusionShell.tsx\`):\*\* Renders. Calls \`useWebSocket\` hook.

9\.  \*\*Frontend (\`useWebSocket.ts\`):\*\* Attempts connection to \`ws://localhost:8000/ws/updates?apiKey=...\`. Sends API key from \`VITE\_WEBSOCKET\_API\_KEY\`.

10\. \*\*Backend (\`websocket.py\` \- \`/ws/updates\`):\*\* \`verify\_ws\_api\_key\` dependency runs, checks query param against \`settings.API\_KEY\`. If matches, calls \`manager.connect\`.

11\. \*\*Backend (\`connection\_manager.py\`):\*\* Adds WebSocket to \`active\_connections\`, logs connection.

12\. \*\*Frontend (\`useWebSocket.ts\`):\*\* \`onopen\` fires. Sets Zustand \`websocketStatus\` to 'connected'. \`isConnected\` becomes true.

13\. \*\*Frontend (\`FusionShell.tsx\`):\*\* \`useEffect\` sees \`isConnected\` is true. Calls \`fetchChats\` action.

14\. \*\*Frontend (\`useFusionStore.ts\` \- \`fetchChats\`):\*\* Sets \`isChatsLoading\` to true. Calls \`apiClient.get('/whatsapp/chats')\`. \`apiClient\` adds JWT header.

15\. \*\*Backend (\`whatsapp.py\` \- \`/chats\`):\*\* \`CurrentUser\` dependency validates JWT. Fetches chats from MongoDB (empty initially). Returns empty list \`\[\]\`.

16\. \*\*Frontend (\`useFusionStore.ts\` \- \`fetchChats\`):\*\* Calls \`setChats\` with empty list. Sets \`isChatsLoading\` false. \`chatModes\` remains empty.

17\. \*\*Frontend (\`WhatsAppView.tsx\`):\*\* Renders. \`ChatList\` shows "No active chats found." Main area shows "Select a chat".

    \*   \*\*Verdict:\*\* Seems logically sound. Relies on correct \`.env\` setup and backend services running. JWT & API Key auth flows look okay for this stage.

\---

\*\*Flow 2: Receiving WhatsApp Message (Human Mode)\*\*

1\.  \*\*Meta \-\> Backend (\`whatsapp.py\` \- \`POST /webhook\`):\*\* Webhook arrives. \`verify\_meta\_signature\` runs. Payload parsed into \`WhatsAppWebhookPayload\`.

2\.  \*\*Backend (\`process\_incoming\_message\`):\*\*

    \*   Extracts data (sender, WAMI, content, type='text', timestamp).

    \*   Upserts message doc into \`whatsapp\_messages\`.

    \*   Upserts chat doc into \`whatsapp\_chats\`, sets \`mode='human'\`, increments \`unread\_count\`.

    \*   Formats message using \`WhatsAppMessageAPI\`.

    \*   Calls \`ws\_manager.broadcast\` with \`{ type: "new\_whatsapp\_message", payload: ... }\`.

    \*   Checks chat mode (finds 'human'). Skips agent task enqueue.

3\.  \*\*Backend (\`connection\_manager.py\`):\*\* Sends JSON payload to all connected WebSockets.

4\.  \*\*Frontend (\`useWebSocket.ts\`):\*\* \`onmessage\` receives event. Parses JSON. Sees \`type: "new\_whatsapp\_message"\`. Calls \`addMessageToChat\` Zustand action.

5\.  \*\*Frontend (\`useFusionStore.ts\` \- \`addMessageToChat\`):\*\* Adds message to the \`messages\[chat\_id\]\` array, keeps it sorted. Updates \`chats\` array \`last\_message\_ts\`.

6\.  \*\*Frontend (\`WhatsAppView.tsx\`):\*\* Re-renders due to store change.

    \*   \`ChatList\` potentially shows updated timestamp/unread count.

    \*   If the message was for the \`activeChatId\`, the new \`MessageBubble\` appears in the main view, scrolled into view.

    \*   \*\*Verdict:\*\* Looks good. Data flows correctly, state updates trigger UI changes. Assumes Mongo upserts work as expected.

\---

\*\*Flow 3: Sending WhatsApp Message (Human Mode)\*\*

1\.  \*\*Frontend (\`WhatsAppView.tsx\` / \`MessageInput.tsx\`):\*\* User types message, clicks send. \`handleSend\` is called.

2\.  \*\*Frontend (\`useFusionStore.ts\` \- \`sendHumanMessage\`):\*\* Action is called. Makes \`POST /api/v1/whatsapp/send\` request via \`apiClient\` (with JWT).

3\.  \*\*Backend (\`whatsapp.py\` \- \`/send\`):\*\* \`CurrentUser\` validates JWT. Endpoint receives payload.

    \*   Stores outgoing message in MongoDB (\`sender\_id='employee:...'\`, \`status='pending\_queue'\`).

    \*   Enqueues \`send\_whatsapp\_message\` Celery task, passing recipient ID, content, internal message ID, trace ID.

    \*   Formats outgoing message using \`WhatsAppMessageAPI\`.

    \*   Broadcasts the outgoing message via \`ws\_manager.broadcast\`.

    \*   Returns \`202 Accepted\` with \`{"status": "queued", "internal\_message\_id": ...}\`.

4\.  \*\*Frontend (\`useWebSocket.ts\`):\*\* Receives the broadcasted outgoing message. \`onmessage\` calls \`addMessageToChat\`.

5\.  \*\*Frontend (\`useFusionStore.ts\` \- \`addMessageToChat\`):\*\* Adds the outgoing message to the state.

6\.  \*\*Frontend (\`WhatsAppView.tsx\`):\*\* Re-renders, showing the newly sent message (with 'pending\_queue' status initially).

7\.  \*\*Backend (Celery Worker \- \`tasks\_whatsapp.py\`):\*\* Picks up \`send\_whatsapp\_message\` task.

    \*   Calls \`whatsapp\_service.send\_whatsapp\_text\_message\` (which calls Meta API stub). Assume it returns \`(True, "WAMI\_FROM\_META")\`.

    \*   Updates message status in MongoDB to \`sent\`, stores \`official\_wami\`.

    \*   Broadcasts status update \`{"type": "whatsapp\_message\_status", "payload": {"id": internal\_id, "status": "sent", "wami": ...}}\` via \`ws\_manager\`.

8\.  \*\*Frontend (\`useWebSocket.ts\`):\*\* Receives status update. Calls \`updateMessageStatusInChat\`.

9\.  \*\*Frontend (\`useFusionStore.ts\` \- \`updateMessageStatusInChat\`):\*\* Finds message by \`internal\_message\_id\`, updates its status to \`sent\`.

10\. \*\*Frontend (\`WhatsAppView.tsx\` / \`MessageBubble.tsx\`):\*\* Re-renders, status icon changes to single check.

11\. \*\*Backend (Later):\*\* Receives 'delivered'/'read' status webhook \-\> \`process\_status\_update\` \-\> updates DB \-\> broadcasts WS \-\> Frontend updates status icon again.

    \*   \*\*Verdict:\*\* Flow seems correct. Relies heavily on WebSockets for UI updates after initial send. Status updates look feasible. Potential race condition: If WS message arrives \*before\* API call returns, UI might show message before input clears? (Minor).

\---

\*\*Flow 4: Agent Command Execution\*\*

1\.  \*\*Frontend (\`ChatGPTView.tsx\`):\*\* User types prompt, clicks send. \`handleSendMessage\` calls \`sendCommand\` store action.

2\.  \*\*Frontend (\`useFusionStore.ts\` \- \`sendCommand\`):\*\* Sets \`isCommandLoading=true\`. Adds user prompt to \`commandHistory\`. Calls \`apiClient.post('/command', { prompt })\`.

3\.  \*\*Backend (\`command.py\` \- \`/command\`):\*\* \`CurrentUser\` validates JWT. Enqueues \`process\_agent\_command\_task\` Celery task, passing prompt, user, context, trace ID. Returns \`202 Accepted\` with \`{ status: "accepted", job\_id: ... }\`.

4\.  \*\*Frontend (\`useFusionStore.ts\` \- \`sendCommand\`):\*\* Receives 202 response. Adds assistant "accepted" message to \`commandHistory\` with \`job\_id\`. Sets \`isCommandLoading=false\`. Sets \`activeJobId\`.

5\.  \*\*Frontend (\`ChatGPTView.tsx\`):\*\* Re-renders, shows user prompt and "accepted" response with job ID. Input enabled again.

6\.  \*\*Backend (Celery Worker \- \`tasks\_agent.py\`):\*\* Picks up \`process\_agent\_command\_task\`.

    \*   Interprets intent using \`ai\_service\` (e.g., detects 'summarize\_chat').

    \*   Finds action \`summarize\_chat\` in \`ACTION\_MAP\`.

    \*   Calls \`basic\_actions.summarize\_chat\`, passing context (needs \`chat\_id\` passed from frontend \`CommandRequest\`\!).

    \*   \`summarize\_chat\` fetches messages from Mongo, calls \`ai\_service\` for summary.

    \*   Task receives result (e.g., \`{"success": True, "message": "Summary generated.", "details": {"summary": ...}}\`).

    \*   Task formats final result \`{"status": "completed", ...}\`.

    \*   \*\*(Missing Piece):\*\* Task needs to broadcast its final result via WebSocket/PubSub, associated with the \`job\_id\`.

7\.  \*\*Frontend (\`useWebSocket.ts\` / Store):\*\* Needs logic to listen for \`command\_result\` (or similar) events from WS, find the corresponding 'accepted' message in \`commandHistory\` by \`job\_id\`, and update it with the final result/status.

    \*   \*\*Verdict:\*\* Basic flow is there. Needs context passing from frontend command. \*\*Crucially missing the feedback loop\*\* from the completed Celery task back to the frontend via WebSocket/PubSub. Polling \`/command/{job\_id}/status\` is an alternative but less ideal. \`ChatGPTView\` needs updating to display intermediate/final states based on WS/polling.

\---

\*\*Flow 5: Switching to Agent Mode & Receiving WA Message\*\*

1\.  \*\*Frontend (\`WhatsAppView.tsx\`):\*\* User clicks mode toggle button for \`chat\_id\_123\`. \`handleModeToggle\` calls \`changeChatMode\` store action.

2\.  \*\*Frontend (\`useFusionStore.ts\` \- \`changeChatMode\`):\*\* Calls API \`POST /whatsapp/chats/123/mode\` with \`{"mode": "agent"}\`.

3\.  \*\*Backend (\`whatsapp.py\` \- \`/mode\`):\*\* \`CurrentUser\` validates JWT. Updates chat \`123\` mode to 'agent' in MongoDB. Broadcasts \`{ type: "whatsapp\_chat\_mode\_update", payload: {"chat\_id": "123", "mode": "agent"} }\` via \`ws\_manager\`. Returns \`200 OK\`.

4\.  \*\*Frontend (\`useWebSocket.ts\`):\*\* Receives WS event. Calls \`setChatMode\` store action.

5\.  \*\*Frontend (\`useFusionStore.ts\` \- \`setChatMode\`):\*\* Updates \`chatModes\['123'\]\` to 'agent'. Updates mode in the \`chats\` array as well.

6\.  \*\*Frontend (\`WhatsAppView.tsx\`):\*\* Re-renders. Header shows "Agent Active". \`MessageInput\` becomes disabled because \`useChatMode("123")\` now returns 'agent'.

7\.  \*\*Meta \-\> Backend (\`whatsapp.py\` \- \`/webhook\`):\*\* \*New\* message arrives for chat \`123\`. \`process\_incoming\_message\` runs.

    \*   Stores message, updates chat, broadcasts via WS (as before).

    \*   \*\*Checks mode:\*\* Finds \`mode \== 'agent'\` for chat \`123\` in MongoDB.

    \*   Enqueues \`process\_agent\_whatsapp\_message\` Celery task for this message.

8\.  \*\*Backend (Celery Worker \- \`tasks\_whatsapp.py\`):\*\* Picks up \`process\_agent\_whatsapp\_message\`.

    \*   \*\*(Implemented in this phase):\*\* Fetches history, calls AI, saves agent response (\`sender\_id='agent'\`), enqueues \`send\_whatsapp\_message\` task.

    \*   Broadcasts the \*agent's\* response message via \`ws\_manager\`.

9\.  \*\*Frontend (\`useWebSocket.ts\`):\*\* Receives \*both\* the original incoming message \*and\* the agent's response message via WS. Calls \`addMessageToChat\` for both.

10\. \*\*Frontend (\`WhatsAppView.tsx\`):\*\* Re-renders, showing the incoming user message and the subsequent agent message (styled differently). Input remains disabled.

    \*   \*\*Verdict:\*\* This flow looks feasible with the Phase 2 backend implementations. The key is the backend checking the mode before enqueueing the agent task and the frontend reacting to the mode change from the WS event.

\---

\*\*Overall Assessment & Missing Pieces:\*\*

\*   \*\*Core logic seems sound.\*\* The separation of concerns between API, Worker, Services, and Frontend state management appears correct.

\*   \*\*Critical Missing Piece:\*\* Real-time feedback for \*\*agent commands\*\* (Flow 4\) from Celery back to the frontend. \*\*Recommendation:\*\* Use Redis Pub/Sub. Celery task publishes result to a Redis channel (\`command\_results:{job\_id}\` or similar). The FastAPI backend's WebSocket part needs a background task that subscribes to Redis Pub/Sub and forwards relevant messages to the correct WebSocket client(s).

\*   \*\*WhatsApp Media/Other Types:\*\* Not handled yet. Requires Meta API calls for download and frontend UI components.

\*   \*\*Real Agent Actions:\*\* \`tools/actions.py\` needs significant implementation.

\*   \*\*Error Handling:\*\* Needs refinement, especially user-facing error messages in the frontend and more specific error handling/retries in the backend.

\*   \*\*Testing:\*\* Completely missing. Essential before production.

\*   \*\*Database Indexing:\*\* Crucial for MongoDB performance, especially on \`chat\_id\` and \`timestamp\` in \`whatsapp\_messages\`.

\*   \*\*Scalability:\*\* In-memory \`ConnectionManager\` might not scale. Redis could be used to store connection/user mapping if needed. Celery worker concurrency needs tuning.

\*   \*\*Security:\*\* JWT refresh tokens, more granular permissions, input sanitization needed. WebSocket auth needs to be robust (JWT better than static API key).

This detailed walkthrough confirms the architecture is viable but highlights the need for the WebSocket feedback loop for agent commands and the implementation of the actual agent actions and WA media handling as the next major steps after Phase 2 frontend implementation.

Okay, let's "Do it"\! We'll implement the \*\*final crucial step\*\* identified in the testing walkthrough: the \*\*real-time feedback loop for agent commands\*\* (Flow 4).

\*\*Approach:\*\* We will use \*\*Redis Pub/Sub\*\*.

1\.  \*\*Backend (\`tasks\_agent.py\`):\*\* When the \`process\_agent\_command\_task\` finishes (successfully or with failure after retries), it will publish the final result to a specific Redis channel associated with the job ID.

2\.  \*\*Backend (WebSocket Handling):\*\* We need a mechanism within the FastAPI application (specifically related to the WebSocket endpoint/manager) to listen to these Redis Pub/Sub channels and forward the results to the correct connected frontend client via their WebSocket connection.

\*\*Implementation Steps:\*\*

\---

\*\*PART 1: Backend (\`promptos\_backend\`) \- Redis Pub/Sub Integration\*\*

\---

\*\*1. Add Redis Client for Pub/Sub\*\*

We already use \`redis\` for Celery. We can reuse the connection settings or create a dedicated client instance for Pub/Sub within the WebSocket part of the application. Let's add a utility for creating a Pub/Sub capable client.

\*\*\`promptos\_backend/app/core/redis\_client.py\` (New File)\*\*

\`\`\`python

import redis.asyncio as redis \# Use asyncio version of redis library

from app.core.config import settings

from loguru import logger

from typing import Optional

\_redis\_pool: Optional\[redis.ConnectionPool\] \= None

\_redis\_client: Optional\[redis.Redis\] \= None

async def connect\_redis():

    """Initializes the Redis connection pool and client for Pub/Sub and caching."""

    global \_redis\_pool, \_redis\_client

    if \_redis\_client:

        logger.debug("Redis client already connected.")

        return

    logger.info(f"Connecting to Redis at {settings.REDIS\_URL}...")

    try:

        \# Create a connection pool

        \_redis\_pool \= redis.ConnectionPool.from\_url(

            settings.REDIS\_URL,

            decode\_responses=True, \# Decode responses to strings automatically

            max\_connections=20 \# Adjust pool size as needed

        )

        \# Create client instance from pool

        \_redis\_client \= redis.Redis(connection\_pool=\_redis\_pool)

        \# Test connection

        await \_redis\_client.ping()

        logger.success("Redis connection successful.")

    except Exception as e:

        logger.critical(f"FATAL: Failed to connect to Redis: {e}", exc\_info=True)

        \_redis\_pool \= None

        \_redis\_client \= None

        \# Consider raising SystemExit or handling appropriately

        raise SystemExit(f"Redis connection failed: {e}")

async def close\_redis():

    """Closes the Redis connection pool."""

    global \_redis\_pool, \_redis\_client

    if \_redis\_client:

        logger.info("Closing Redis connection...")

        try:

            \# Close the client first (which uses the pool)

            await \_redis\_client.close()

             \# Older versions might need pool.disconnect()

            if \_redis\_pool: await \_redis\_pool.disconnect()

            logger.info("Redis connection closed.")

        except Exception as e:

            logger.error(f"Error closing Redis connection: {e}")

        finally:

             \_redis\_client \= None

             \_redis\_pool \= None

def get\_redis\_client() \-\> redis.Redis:

    """Returns the initialized Redis client instance."""

    if \_redis\_client is None:

        logger.error("Redis client is not initialized. Call connect\_redis() first.")

        raise RuntimeError("Redis client not available")

    return \_redis\_client

\`\`\`

\*\*2. Update \`app/main.py\` Lifespan Manager\*\*

\*   Connect/disconnect the new Redis client during startup/shutdown.

\`\`\`python

\# promptos\_backend/app/main.py

\# ... other imports ...

from app.db.mongo\_client import connect\_to\_mongo, close\_mongo\_connection

\# \--- Import Redis client functions \---

from app.core.redis\_client import connect\_redis, close\_redis, get\_redis\_client

\# Import WebSocket listener task starter

from app.websocket.listeners import start\_redis\_command\_listener, stop\_redis\_command\_listener

\# ... (Logging and Sentry setup remains the same) ...

\# \--- Lifespan Context Manager (Updated) \---

@asynccontextmanager

async def lifespan(app: FastAPI):

    logger.info(f"Starting up {settings.PROJECT\_NAME}...")

    \# Connect dependencies concurrently

    await asyncio.gather(

        connect\_to\_mongo(),

        connect\_redis() \# Connect Redis

    )

    \# Start background listener for Redis Pub/Sub ONLY AFTER Redis is connected

    await start\_redis\_command\_listener(get\_redis\_client()) \# Start the listener task

    yield \# Application runs here

    logger.info(f"Shutting down {settings.PROJECT\_NAME}...")

    \# Disconnect dependencies concurrently

    await asyncio.gather(

        stop\_redis\_command\_listener(), \# Stop the listener task first

        close\_mongo\_connection(),

        close\_redis() \# Disconnect Redis

    )

    logger.info("Shutdown sequence finished.")

\# ... (FastAPI app instance, Middlewares, Routers, Root Endpoint remain the same) ...

\# \--- Need asyncio for gather \---

import asyncio

\`\`\`

\*\*3. Modify Celery Agent Task (\`tasks\_agent.py\`)\*\*

\*   Publish the final result to a Redis channel.

\`\`\`python

\# promptos\_backend/app/worker/tasks\_agent.py

from app.worker.celery\_app import celery\_app

from loguru import logger

from app.core.logging\_config import trace\_id\_var

import uuid

import asyncio

from typing import Dict, Any, Optional, List

import json \# For serializing result for Redis

\# Import AI Service, Actions, MCP Client (same as before)

try:

    from app.services import ai\_service

    from app.tools.basic\_actions import ACTION\_MAP

    from app.services.mcp\_service import mcp\_client

    ENGINE\_AVAILABLE \= True

except ImportError as e:

     logger.error(f"Agent dependencies import error: {e}"); ENGINE\_AVAILABLE \= False

     \# Dummy objects... (same as before)

     async def dummy\_ai\_call(\*args, \*\*kwargs): return "AI Service Unavailable"

     ai\_service \= type('obj', (object,), {'generate\_chat\_response': dummy\_ai\_call})()

     async def dummy\_mcp\_call(\*args, \*\*kwargs): return {"success": False, "error": "MCP Unavailable"}

     mcp\_client \= type('obj', (object,), {'execute\_tool': dummy\_mcp\_call})()

     ACTION\_MAP \= {}

\# \--- Import Redis Client \---

\# Worker needs its own connection or way to access the shared client pool

\# For simplicity, let's create a connection within the task when needed.

\# Better: Pass Redis client instance or use a shared connection setup.

import redis

from app.core.config import settings \# Need redis URL from settings

def get\_task\_redis\_client() \-\> redis.Redis:

     \# Creates a sync client suitable for publishing from sync Celery task

     \# Consider using redis.asyncio if the task becomes fully async with libraries like celery-pool-asyncio

     try:

          return redis.Redis.from\_url(settings.REDIS\_URL, decode\_responses=True)

     except Exception as e:

          logger.error(f"Failed to create Redis client in task: {e}")

          return None

@celery\_app.task(bind=True, name="agent.process\_command", max\_retries=1, default\_retry\_delay=30, acks\_late=True)

def process\_agent\_command\_task(self, prompt: str, user\_id: str | None \= None, context: dict | None \= None, trace\_id: str | None \= None):

    """Celery task: Interpret command, execute action/tool loop, publish result."""

    current\_trace\_id \= trace\_id or str(uuid.uuid4()); token \= trace\_id\_var.set(current\_trace\_id)

    job\_id \= self.request.id \# Get Celery job ID

    log \= logger.bind(trace\_id=current\_trace\_id, task\_name=self.name, job\_id=job\_id, user\_id=user\_id or "N/A", prompt\_preview=prompt\[:80\]+"...")

    log.info("Received agent command task for processing.")

    if not ENGINE\_AVAILABLE: log.error("Agent dependencies unavailable."); return {"status": "error", "message": "Agent engine unavailable"}

    if not context: context \= {}

    final\_result \= None \# Store final result for publishing

    try:

        messages: List\[ai\_service.OpenAIMessage\] \= \[

            {"role": "system", "content": "You are PromptOS..."}, \# Keep system prompt

            {"role": "user", "content": prompt}

        \]

        log.info("Calling AI service with tool support...")

        \# Run the async AI service function

        final\_response\_text \= asyncio.run(

            ai\_service.generate\_chat\_response(

                messages=messages, stream=False, enable\_tools=True

            )

        )

        if not isinstance(final\_response\_text, str):

             raise TypeError("AI service did not return a final string response.")

        log.success("Agent command processing completed successfully.")

        final\_result \= {

            "status": "completed", \# Mark as completed here

            "message": final\_response\_text,

            "details": {"intermediate\_steps\_omitted": True}, \# Or enhance AI service to return steps

            "job\_id": job\_id,

            "user\_id": user\_id \# Include user ID for potential WS routing

        }

        return final\_result \# Return result for Celery backend

    except Exception as e:

        log.exception("Error encountered during agent command processing task.")

        error\_message \= f"Task failed: {e}"

        final\_result \= {

            "status": "failed",

            "message": error\_message,

            "job\_id": job\_id,

            "user\_id": user\_id

        }

        \# Handle retries

        try:

            retry\_countdown \= int((self.default\_retry\_delay or 30\) \* (2 \*\* self.request.retries))

            log.warning(f"Retrying task in {retry\_countdown}s (Attempt {self.request.retries \+ 1}/{self.max\_retries}).")

            self.retry(exc=e, countdown=retry\_countdown)

            \# If retry is called, the code below won't execute in this attempt

        except self.MaxRetriesExceededError:

            log.error("Max retries exceeded for agent command.")

            \# Publish final failure after max retries

            redis\_client \= get\_task\_redis\_client()

            if redis\_client:

                try:

                    channel \= f"command\_result:{job\_id}"

                    payload \= json.dumps(final\_result)

                    redis\_client.publish(channel, payload)

                    log.info(f"Published final FAILURE result to Redis channel: {channel}")

                except Exception as pub\_e:

                    log.error(f"Failed to publish final FAILURE result to Redis: {pub\_e}")

                finally:

                     redis\_client.close()

            return final\_result \# Return failure for Celery backend

        except Exception as retry\_err:

             log.exception(f"Failed to initiate retry: {retry\_err}")

             \# Publish failure result if retry mechanism fails

             redis\_client \= get\_task\_redis\_client()

             if redis\_client:

                try:

                    channel \= f"command\_result:{job\_id}"

                    payload \= json.dumps(final\_result) \# Publish the failure result

                    redis\_client.publish(channel, payload)

                    log.info(f"Published FAILURE result (retry failed) to Redis channel: {channel}")

                except Exception as pub\_e:

                    log.error(f"Failed to publish FAILURE result (retry failed) to Redis: {pub\_e}")

                finally:

                     redis\_client.close()

             raise e \# Reraise original exception

    finally:

        trace\_id\_var.reset(token)

        \# \--- Publish the final result (success or failure after retries) \---

        if final\_result: \# Ensure final\_result has been set

             redis\_client \= get\_task\_redis\_client()

             if redis\_client:

                 try:

                     \# Use job\_id specific channel for targeted delivery

                     channel \= f"command\_result:{job\_id}"

                     payload \= json.dumps(final\_result)

                     redis\_client.publish(channel, payload)

                     log.info(f"Published final result ({final\_result.get('status')}) to Redis channel: {channel}")

                 except Exception as pub\_e:

                     log.error(f"Failed to publish final result to Redis: {pub\_e}")

                 finally:

                      redis\_client.close() \# Close the connection created in the task

             else:

                  log.error("Cannot publish final result: Redis client unavailable.")

\`\`\`

\*\*4. Create WebSocket Listener for Redis Pub/Sub (Backend)\*\*

\*   This runs as a background task within the FastAPI application.

\*\*\`promptos\_backend/app/websocket/listeners.py\` (New File)\*\*

\`\`\`python

import asyncio

import json

from loguru import logger

import redis.asyncio as redis \# Use async redis

from app.websocket.connection\_manager import manager as ws\_manager \# Import WS manager

from app.core.logging\_config import trace\_id\_var \# For setting trace ID context

import uuid

\# \--- Background Task Control \---

\_listener\_task: Optional\[asyncio.Task\] \= None

\_pubsub\_client: Optional\[redis.client.PubSub\] \= None

\_redis\_client\_listener: Optional\[redis.Redis\] \= None \# Separate client for pubsub listener

async def \_redis\_listener(redis\_client: redis.Redis, pubsub: redis.client.PubSub):

    """Listens to Redis Pub/Sub channels and processes messages."""

    log \= logger.bind(service="RedisListener")

    log.info("Redis Pub/Sub listener started.")

    try:

        \# Subscribe to pattern matching channels like command\_result:\<job\_id\>

        \# Using psubscribe for pattern matching

        await pubsub.psubscribe("command\_result:\*")

        log.info("Subscribed to 'command\_result:\*' channels.")

        while True:

            try:

                \# Listen for messages using the pubsub client

                \# timeout=None makes it block indefinitely until a message or error

                message \= await pubsub.get\_message(ignore\_subscribe\_messages=True, timeout=None)

                if message and message.get("type") \== "pmessage": \# Check type for psubscribe

                    channel \= message\["channel"\]

                    data\_str \= message\["data"\]

                    log.debug(f"Received message on Redis channel: {channel}")

                    try:

                        \# Set trace ID for processing this message

                        \# Extract job ID from channel name

                        job\_id \= channel.split(":")\[-1\] if ":" in channel else "unknown\_job"

                        trace\_id \= str(uuid.uuid4()) \# Generate new trace ID for this processing step

                        token \= trace\_id\_var.set(trace\_id)

                        log \= logger.bind(trace\_id=trace\_id, service="RedisListener", job\_id=job\_id, redis\_channel=channel)

                        \# Decode JSON payload from Celery task

                        result\_data \= json.loads(data\_str)

                        log.info(f"Processing command result: Status='{result\_data.get('status')}'")

                        \# \--- Forward to relevant WebSocket client \---

                        user\_id \= result\_data.get("user\_id")

                        if user\_id:

                            ws\_payload \= {

                                "type": "agent\_command\_update",

                                "payload": result\_data \# Forward the whole result

                            }

                            log.debug(f"Forwarding result to user '{user\_id}' via WebSocket...")

                            \# Use the connection manager to send to the specific user

                            await ws\_manager.send\_personal\_message(ws\_payload, user\_id)

                        else:

                            log.warning("Result received from Redis is missing 'user\_id'. Cannot forward via WebSocket.")

                        trace\_id\_var.reset(token) \# Reset context var

                    except json.JSONDecodeError:

                        log.error(f"Failed to decode JSON data from Redis channel '{channel}': {data\_str\[:200\]}...")

                    except Exception as processing\_err:

                         \# Log errors during forwarding/processing but keep listener alive

                        log.exception(f"Error processing message from Redis channel '{channel}': {processing\_err}")

            except asyncio.TimeoutError:

                 \# Timeout occurred (if timeout set in get\_message), continue loop

                 await asyncio.sleep(0.1) \# Prevent busy-waiting if timeout used

                 continue

            except redis.ConnectionError as redis\_conn\_err:

                 log.error(f"Redis connection error in listener: {redis\_conn\_err}. Attempting reconnect...")

                 await asyncio.sleep(5) \# Wait before potentially retrying (main loop might handle reconnect)

                 \# TODO: Add more robust reconnect logic if pubsub doesn't handle it automatically

                 break \# Exit inner loop on connection error, outer loop might retry connection

            except Exception as e:

                \# Catch broader errors in the listen loop

                log.exception(f"Unexpected error in Redis listener loop: {e}")

                await asyncio.sleep(5) \# Wait before continuing

    except asyncio.CancelledError:

        log.info("Redis listener task cancelled.")

    except Exception as e:

        log.exception(f"Redis listener failed critically: {e}")

    finally:

        log.info("Cleaning up Redis listener...")

        if pubsub:

            try:

                await pubsub.unsubscribe() \# Unsubscribe from channels

                await pubsub.close() \# Close the pubsub client

                log.info("Redis PubSub client closed.")

            except Exception as pe:

                 log.error(f"Error closing PubSub client: {pe}")

        \# Global redis client closed by main app lifespan

async def start\_redis\_command\_listener(redis\_client: redis.Redis):

    """Starts the Redis Pub/Sub listener as a background task."""

    global \_listener\_task, \_pubsub\_client, \_redis\_client\_listener

    if \_listener\_task and not \_listener\_task.done():

        logger.warning("Redis listener task already running.")

        return

    logger.info("Starting Redis command result listener task...")

    try:

        \# Create a new client instance specifically for the blocking pubsub listener

        \# This prevents blocking the main client used by the API/other parts

        \_redis\_client\_listener \= redis.Redis(connection\_pool=redis\_client.connection\_pool) \# Share pool if safe, or create new

        \_pubsub\_client \= \_redis\_client\_listener.pubsub()

        \# Create and store the background task

        \_listener\_task \= asyncio.create\_task(\_redis\_listener(redis\_client, \_pubsub\_client))

        logger.info("Redis listener background task created.")

    except Exception as e:

        logger.error(f"Failed to start Redis listener task: {e}", exc\_info=True)

async def stop\_redis\_command\_listener():

    """Stops the Redis Pub/Sub listener background task."""

    global \_listener\_task, \_pubsub\_client, \_redis\_client\_listener

    if \_listener\_task and not \_listener\_task.done():

        logger.info("Stopping Redis listener task...")

        \_listener\_task.cancel() \# Request cancellation

        try:

            await \_listener\_task \# Wait for task to finish cancellation

            logger.info("Redis listener task stopped.")

        except asyncio.CancelledError:

            logger.info("Redis listener task acknowledged cancellation.")

        except Exception as e:

            logger.error(f"Error during listener task shutdown: {e}", exc\_info=True)

    else:

        logger.info("Redis listener task not running or already stopped.")

    \# Clean up pubsub and listener client if they exist

    if \_pubsub\_client:

        try: await \_pubsub\_client.close(); logger.info("PubSub client closed.")

        except Exception as e: logger.error(f"Error closing PubSub client during stop: {e}")

        \_pubsub\_client \= None

    if \_redis\_client\_listener:

        try: await \_redis\_client\_listener.close(); logger.info("Listener Redis client closed.")

        except Exception as e: logger.error(f"Error closing Listener Redis client during stop: {e}")

        \_redis\_client\_listener \= None

    \_listener\_task \= None

\`\`\`

\---

\*\*PART 2: Frontend (\`fusion\_app\`) Bulk Modifications\*\*

\---

\*\*1. Update WebSocket Hook (\`useWebSocket.ts\`)\*\*

\*   Add logic to handle the new \`agent\_command\_update\` event.

\`\`\`typescript

// fusion\_app/src/hooks/useWebSocket.ts

import { useEffect, useRef, useState, useCallback } from 'react';

import { useFusionStore } from '@/store/useFusionStore';

import { logger } from '@/utils/logger';

import type { WhatsAppMessageAPI } from '@/store/useFusionStore'; // Reuse types

import type { CommandResponse } from '@/types/command'; // Import command response type

const WS\_URL \= import.meta.env.VITE\_WEBSOCKET\_URL || 'ws://localhost:8000/ws/updates';

const API\_KEY \= import.meta.env.VITE\_WEBSOCKET\_API\_KEY;

const RECONNECT\_DELAY\_MS \= 5000;

export const useWebSocket \= () \=\> {

  const {

      setWebsocketStatus, addMessageToChat, updateMessageStatusInChat,

      setChatMode, addCommandHistory, setActiveJobId // \<-- Add command actions

    } \= useFusionStore(state \=\> ({

    setWebsocketStatus: state.setWebsocketStatus,

    addMessageToChat: state.addMessageToChat,

    updateMessageStatusInChat: state.updateMessageStatusInChat,

    setChatMode: state.setChatMode,

    addCommandHistory: state.addCommandHistory, // \<-- Get action

    setActiveJobId: state.setActiveJobId,       // \<-- Get action

  }), shallow);

  const websocket \= useRef\<WebSocket | null\>(null);

  const reconnectTimeout \= useRef\<NodeJS.Timeout | null\>(null);

  const \[isConnected, setIsConnected\] \= useState(false);

  const connect \= useCallback(() \=\> {

    // (connect logic remains the same as before \- establishes WS connection)

    if (\!API\_KEY) { logger.error("\[WebSocket\] API Key missing."); setWebsocketStatus('error'); return; }

    if (websocket.current && websocket.current.readyState \=== WebSocket.OPEN) { logger.log('\[WebSocket\] Already connected.'); return; }

    if (reconnectTimeout.current) { clearTimeout(reconnectTimeout.current); reconnectTimeout.current \= null; }

    logger.log(\`\[WebSocket\] Connecting to ${WS\_URL}...\`); setWebsocketStatus('connecting');

    const urlWithApiKey \= \`${WS\_URL}?apiKey=${encodeURIComponent(API\_KEY)}\`;

    websocket.current \= new WebSocket(urlWithApiKey);

    websocket.current.onopen \= () \=\> { /\* ... same ... \*/ logger.success('\[WebSocket\] Connected.'); setWebsocketStatus('connected'); setIsConnected(true); if (reconnectTimeout.current) { clearTimeout(reconnectTimeout.current); reconnectTimeout.current \= null; } };

    websocket.current.onmessage \= (event) \=\> {

      try {

        const data \= JSON.parse(event.data);

        logger.debug('\[WebSocket\] Message received:', data);

        switch (data.type) {

          case 'new\_whatsapp\_message':

            const message \= data.payload as WhatsAppMessageAPI;

            if (message?.chat\_id && message.id) { addMessageToChat(message.chat\_id, message); }

            else { logger.warn("\[WS\] Invalid new\_whatsapp\_message payload:", data.payload); }

            break;

          case 'whatsapp\_message\_status':

            const statusPayload \= data.payload;

            if (statusPayload?.chat\_id && statusPayload.id && statusPayload.status) { updateMessageStatusInChat(statusPayload.chat\_id, statusPayload.id, statusPayload.status, statusPayload.wami); }

            else { logger.warn("\[WS\] Invalid whatsapp\_message\_status payload:", statusPayload); }

            break;

          case 'whatsapp\_chat\_mode\_update':

             const modePayload \= data.payload;

             if (modePayload?.chat\_id && modePayload.mode) { setChatMode(modePayload.chat\_id, modePayload.mode); }

             else { logger.warn("\[WS\] Invalid whatsapp\_chat\_mode\_update payload:", modePayload); }

             break;

          // \--- NEW: Handle Agent Command Updates \---

          case 'agent\_command\_update':

             const commandResult \= data.payload as CommandResponse;

             if (commandResult?.job\_id && commandResult.status) {

                  logger.info(\`\[WS\] Received agent command update for Job ${commandResult.job\_id}, Status: ${commandResult.status}\`);

                  // Add a new history entry to show the update

                  addCommandHistory({

                      type: commandResult.status \=== 'failed' ? 'error' : 'assistant', // Or 'intermediate\_step' if backend sends those

                      role: commandResult.status \=== 'failed' ? 'error' : 'assistant',

                      text: commandResult.message,

                      jobId: commandResult.job\_id,

                      details: commandResult.details,

                      status: commandResult.status

                  });

                  // Clear active job ID if task is completed or failed

                  if (commandResult.status \=== 'completed' || commandResult.status \=== 'failed') {

                       setActiveJobId(null);

                  }

             } else {

                  logger.warn("\[WS\] Received invalid agent\_command\_update payload:", commandResult);

             }

             break;

          // \--- End Agent Command Update Handling \---

          case 'status': logger.info(\`\[WS\] Status msg: ${data.detail || data.message}\`); break;

          case 'error': logger.error(\`\[WS\] Error msg: Code ${data.code}, ${data.message}\`); if (data.code \=== 4001\) { websocket.current?.close(1008, "Re-auth needed"); }; break;

          default: logger.log('\[WS\] Received unhandled message type:', data.type);

        }

      } catch (error) { logger.error('\[WS\] Error processing message:', error, 'Raw:', event.data); }

    };

    websocket.current.onerror \= (error) \=\> { /\* ... same ... \*/ logger.error('\[WS\] Error:', error); setWebsocketStatus('error'); setIsConnected(false); };

    websocket.current.onclose \= (event) \=\> { /\* ... same reconnect logic ... \*/ logger.warn(\`\[WS\] Closed. Code: ${event.code}, Clean: ${event.wasClean}\`); setWebsocketStatus('disconnected'); setIsConnected(false); websocket.current \= null; if (\!event.wasClean && event.code \!== 1000 && event.code \!== 1008\) { logger.info(\`\[WS\] Scheduling reconnect...\`); if (reconnectTimeout.current) clearTimeout(reconnectTimeout.current); reconnectTimeout.current \= setTimeout(connect, RECONNECT\_DELAY\_MS); } else { logger.info("\[WS\] Connection closed normally or due to auth issue.") } };

  // eslint-disable-next-line react-hooks/exhaustive-deps

  }, \[setWebsocketStatus, addMessageToChat, updateMessageStatusInChat, setChatMode, addCommandHistory, setActiveJobId\]); // Added store actions

  const disconnect \= useCallback(() \=\> { /\* ... same disconnect logic ... \*/ if (reconnectTimeout.current) { clearTimeout(reconnectTimeout.current); reconnectTimeout.current \= null; logger.info("\[WS\] Cleared reconnect on manual disconnect.") } if (websocket.current) { logger.log('\[WS\] Manual disconnect...'); websocket.current.close(1000, "User disconnect"); websocket.current \= null; setWebsocketStatus('disconnected'); setIsConnected(false); } }, \[setWebsocketStatus\]);

  // Initial connection on mount

  useEffect(() \=\> { connect(); return () \=\> { disconnect(); }; }, \[connect, disconnect\]); // Added dependencies

  // Keep-alive ping

  useEffect(() \=\> { /\* ... same ping logic ... \*/ let pingInterval: NodeJS.Timeout | null \= null; if (isConnected) { pingInterval \= setInterval(() \=\> { if (websocket.current?.readyState \=== WebSocket.OPEN) { websocket.current.send('ping'); logger.debug("\[WS\] Sent ping"); } }, 30000); } return () \=\> { if (pingInterval) clearInterval(pingInterval); }; }, \[isConnected\]);

  return { connect, disconnect, isConnected };

};

// Import shallow

import { shallow } from 'zustand/shallow';

\`\`\`

\---

\*\*2. Update \`ChatGPTView.tsx\`\*\*

\*   Remove the immediate display of the API response after sending.

\*   Rely solely on WebSocket updates (\`agent\_command\_update\`) to add results to the history.

\*   Potentially show a loading state tied to \`activeJobId\`.

\`\`\`typescript

// fusion\_app/src/components/ChatGPTView.tsx

'use client';

import React, { useState, useEffect, useRef, useCallback } from 'react';

import { motion } from 'framer-motion';

// Import store actions/selectors

import { useFusionStore, useCommandHistory } from '@/store/useFusionStore';

import { logger } from '@/utils/logger';

import type { CommandResponse } from '@/types/command'; // Keep type import

// Icons and Markdown

import { UserIcon as UserIconOutline, PaperAirplaneIcon, ArrowPathIcon } from '@heroicons/react/24/outline';

import { CpuChipIcon, CheckCircleIcon, ExclamationTriangleIcon, InformationCircleIcon, TrashIcon } from '@heroicons/react/24/solid';

import ReactMarkdown from 'react-markdown';

import remarkGfm from 'remark-gfm';

import { shallow } from 'zustand/shallow'; // Import shallow

// \--- Voice Orb Component \---

const VoiceOrbNoir \= () \=\> ( /\* ... same ... \*/ \<motion.div initial={{ scale: 1, opacity: 0.6 }} animate={{ scale: \[1, 1.1, 1\], opacity: \[0.6, 0.8, 0.6\] }} transition={{ duration: 3, repeat: Infinity, ease: "easeInOut" }} className="absolute bottom-16 left-5 md:bottom-20 md:left-10 w-16 h-16 md:w-20 md:h-20 rounded-full bg-gradient-radial from-noir-accent to-blue-900/30 shadow-\[0\_0\_15px\_theme('colors.noir-accent'),\_0\_0\_25px\_rgba(0,240,255,0.4)\] opacity-60 \-z-10" aria-hidden="true" /\>);

// \--- Message Display Component \---

interface DisplayMessageGPT { id: string; text: string; role: 'user' | 'assistant' | 'system' | 'error'; timestamp: number; jobId?: string | null; details?: Record\<string, any\> | null; status?: string; }

const GptMessageBubble \= React.memo(({ turn }: { turn: DisplayMessageGPT }) \=\> { /\* ... same display logic including Markdown ... \*/

    const getRoleIcon \= () \=\> { switch(turn.role) { case 'user': return \<UserIconOutline className="w-4 h-4 text-sky-300" /\>; case 'assistant': return \<CpuChipIcon className="w-4 h-4 text-sky-400" /\>; case 'error': return \<ExclamationTriangleIcon className="w-4 h-4 text-red-400" /\>; case 'system': return \<InformationCircleIcon className="w-4 h-4 text-gray-500" /\>; default: return null; } };

    const bgColor \= turn.role \=== 'user' ? 'bg-sky-900/70' : turn.role \=== 'assistant' ? 'bg-gray-800/80' : turn.role \=== 'error' ? 'bg-red-900/60 text-red-200' : 'bg-gray-900/50 text-gray-500 italic';

    return (

         \<div className={\`flex items-start space-x-3 ${turn.role \=== 'user' ? 'justify-end' : 'justify-start'} group\`}\>

            {turn.role \!== 'user' && ( \<div className="flex-shrink-0 w-6 h-6 rounded-full flex items-center justify-center bg-gray-700 mt-1"\>{getRoleIcon()}\</div\> )}

             \<div className={\`max-w-\[85%\] py-2 px-4 rounded-md whitespace-pre-wrap shadow-md ${bgColor}\`}\>

                 {turn.role \!== 'user' && \<div className="text-\[10px\] font-bold opacity-70 mb-1 uppercase"\>{turn.role}\</div\>}

                 \<div className="text-sm prose prose-invert prose-sm max-w-none prose-p:my-1 prose-code:before:content-none prose-code:after:content-none prose-code:bg-black/30 prose-code:px-1 prose-code:py-0.5 prose-code:rounded prose-code:font-normal"\> \<ReactMarkdown remarkPlugins={\[remarkGfm\]}\>{turn.text}\</ReactMarkdown\> \</div\>

                  {(turn.jobId || (turn.status && turn.status \!== 'completed') || turn.details) && (

                      \<div className="mt-2 pt-1 border-t border-gray-600/50 text-xs opacity-80 space-y-1"\>

                          {turn.status && turn.status \!== 'completed' && \<div className="flex items-center"\>\<span className="font-semibold mr-1"\>Status:\</span\> {turn.status} {turn.status \=== 'executing' && \<ArrowPathIcon className="w-3 h-3 ml-1 animate-spin"/\>}\</div\>}

                          {turn.jobId && \<div\>\<span className="font-semibold mr-1"\>Job ID:\</span\> \<code className="text-xs bg-black/30 px-1 rounded"\>{turn.jobId}\</code\>\</div\>}

                          {turn.details && \<div className="mt-1"\>\<span className="font-semibold"\>Details:\</span\> \<pre className="text-\[11px\] bg-black/20 p-1.5 rounded overflow-x-auto max-h-40 scrollbar-thin scrollbar-thumb-gray-600"\>{JSON.stringify(turn.details, null, 2)}\</pre\>\</div\>}

                      \</div\>

                  )}

             \</div\>

              {turn.role \=== 'user' && ( \<div className="flex-shrink-0 w-6 h-6 rounded-full flex items-center justify-center bg-sky-800 mt-1"\>\<UserIconOutline className="w-4 h-4 text-sky-300" /\>\</div\> )}

         \</div\>

    );

});

GptMessageBubble.displayName \= 'GptMessageBubble';

// \--- Main ChatGPT View Component \---

export const ChatGPTView \= () \=\> {

    const commandHistory \= useCommandHistory(); // Use selector for history

    const { sendCommand, isCommandLoading, clearCommandHistory, activeJobId } \= useFusionStore(state \=\> ({

        sendCommand: state.sendCommand,

        isCommandLoading: state.isCommandLoading, // Loading state for initial API call

        clearCommandHistory: state.clearCommandHistory,

        activeJobId: state.activeJobId // Track if a job is running async

    }), shallow);

    const \[inputValue, setInputValue\] \= useState('');

    const messagesEndRef \= useRef\<HTMLDivElement\>(null);

    const scrollToBottom \= () \=\> { messagesEndRef.current?.scrollIntoView({ behavior: "smooth" }); };

    useEffect(scrollToBottom, \[commandHistory\]);

    const handleSendMessage \= useCallback(async (e?: React.FormEvent) \=\> {

        e?.preventDefault();

        const prompt \= inputValue.trim();

        if (\!prompt || isCommandLoading) return; // Use store loading state

        setInputValue('');

        // Call store action \- it handles adding user prompt, API call, and initial response display

        await sendCommand(prompt);

    }, \[inputValue, isCommandLoading, sendCommand\]);

    // Determine if \*any\* job is currently executing based on the last history item or activeJobId

    const isAgentProcessing \= useMemo(() \=\> {

        if (isCommandLoading) return true; // If API call is in progress

        if (activeJobId) return true; // If store explicitly tracks an active job

        // Fallback: check last history item status (less reliable)

        const lastItem \= commandHistory\[commandHistory.length \- 1\];

        return lastItem?.status \=== 'executing' || lastItem?.status \=== 'accepted';

    }, \[commandHistory, isCommandLoading, activeJobId\]);

    return (

        \<div className="flex flex-col h-full bg-noir-bg text-noir-text font-mono overflow-hidden"\>

            {/\* Header \*/}

            \<header className="p-3 border-b border-noir-border text-center flex-shrink-0 flex justify-between items-center"\>

                 \<span className="w-10"\>\</span\> {/\* Spacer \*/}

                 \<h2 className="text-sm uppercase tracking-widest text-gray-400"\>PromptOS Command\</h2\>

                 \<button onClick={clearCommandHistory} title="Clear History" className="p-1 text-gray-500 hover:text-red-400 disabled:opacity-50" disabled={commandHistory.length \=== 0 || isAgentProcessing}\> \<TrashIcon className="w-5 h-5" /\> \</button\>

            \</header\>

            {/\* Message List \*/}

            \<main className="flex-grow overflow-y-auto p-4 space-y-4 relative scrollbar-thin scrollbar-thumb-gray-700 scrollbar-track-transparent"\>

                 \<VoiceOrbNoir /\>

                 {commandHistory.length \=== 0 && ( \<div className="text-center text-gray-500 pt-10"\>Enter command for PromptOS agent.\</div\> )}

                 {commandHistory.map((turn) \=\> \<GptMessageBubble key={turn.id} turn={turn} /\>)}

                 {/\* Optional: Show persistent loading indicator if agent is processing \*/}

                 {isAgentProcessing && \!isCommandLoading && (

                      \<div className="flex justify-start items-center text-sm text-gray-400 italic mt-2"\>

                           \<ArrowPathIcon className="w-4 h-4 mr-2 animate-spin" /\>

                           Agent is processing (Job ID: {activeJobId || '...'})

                      \</div\>

                 )}

                 \<div ref={messagesEndRef} className="h-1" /\>

            \</main\>

             {/\* Input Area \*/}

             \<footer className="p-3 bg-noir-bg border-t border-noir-border flex-shrink-0"\>

                \<form onSubmit={handleSendMessage} className="flex items-center space-x-2"\>

                    \<textarea

                        value={inputValue}

                        onChange={(e) \=\> setInputValue(e.target.value)}

                        placeholder="Enter command..."

                        disabled={isAgentProcessing} // Disable input if agent is processing \*any\* command

                        rows={1}

                        className="flex-grow px-4 py-2 rounded-md bg-noir-input-bg text-noir-text focus:outline-none focus:ring-2 focus:ring-noir-accent border border-noir-border placeholder-gray-500 disabled:opacity-50 resize-none scrollbar-thin scrollbar-thumb-gray-600"

                        onKeyDown={(e) \=\> { if (e.key \=== 'Enter' && \!e.shiftKey) { e.preventDefault(); handleSendMessage(); } e.currentTarget.style.height \= 'auto'; e.currentTarget.style.height \= \`${Math.min(e.currentTarget.scrollHeight, 150)}px\`; }}

                        style={{ maxHeight: '150px' }} aria-label="Command Input"

                    /\>

                    \<button

                        type="submit"

                        disabled={isAgentProcessing || \!inputValue.trim()} // Use combined loading state

                        className="px-4 py-2 bg-noir-input-bg text-noir-accent rounded-md border border-noir-border hover:border-noir-accent focus:outline-none focus:ring-2 focus:ring-noir-accent disabled:opacity-50 disabled:cursor-not-allowed self-end"

                        aria-label="Send Command"

                    \>

                        {isAgentProcessing ? \<ArrowPathIcon className="w-5 h-5 animate-spin" /\> : \<PaperAirplaneIcon className="w-5 h-5" /\>}

                    \</button\>

                \</form\>

             \</footer\>

        \</div\>

    );

};

\`\`\`

\---

\*\*Summary of Frontend Bulk Changes:\*\*

\*   \*\*Zustand Store:\*\* Added state and actions specifically for agent command history and status (\`commandHistory\`, \`isCommandLoading\`, \`activeJobId\`, \`addCommandHistory\`, \`clearCommandHistory\`, \`sendCommand\`). Integrated Immer for easier state updates. Added \`persist\` middleware. Refined WhatsApp actions.

\*   \*\*WebSocket Hook:\*\* Now handles the \`agent\_command\_update\` message type, calling \`addCommandHistory\` to update the UI with results/status received from the backend Redis Pub/Sub listener.

\*   \*\*WhatsAppView:\*\* Mode toggle button implemented, calls \`changeChatMode\` store action. Input field correctly disabled based on \`useChatMode\` selector. \`MessageBubble\` clearly differentiates agent messages. Chat list fetching improved.

\*   \*\*ChatGPTView:\*\*

    \*   Uses the \`sendCommand\` store action to send commands.

    \*   Renders history from \`useCommandHistory\` selector.

    \*   Displays status, job ID, and details received in command responses (now primarily coming via WebSocket updates pushed to the store).

    \*   Uses \`react-markdown\` to render potential Markdown in agent responses.

    \*   Disables input while \*any\* command is processing (\`isAgentProcessing\` derived state). Added clear history button.

\*   \*\*Authentication:\*\* Basic login flow integrated into \`App.tsx\` using Zustand. \`apiClient\` handles adding tokens.

\*   \*\*Types:\*\* Added basic type definitions for WhatsApp and Command responses.

This completes the "Bold & Bulk" modifications for both backend and frontend, integrating the core agent command loop with WebSocket feedback and the WhatsApp agent mode functionality. The next logical step is thorough end-to-end testing of these flows.

