import { createClient } from '@supabase/supabase-js';
import { sessionCookies } from './sessionCookies';

const supabaseUrl = import.meta.env.VITE_SUPABASE_URL;
const supabasePublishableKey = import.meta.env.VITE_SUPABASE_PUBLISHABLE_KEY;

if (!supabaseUrl || !supabasePublishableKey) {
  throw new Error('Missing Supabase environment variables in .env');
}

// The session lives in cookies so the editor's subdomain can use it too.
export const supabase = createClient(supabaseUrl, supabasePublishableKey, {
  auth: { storage: sessionCookies },
});
