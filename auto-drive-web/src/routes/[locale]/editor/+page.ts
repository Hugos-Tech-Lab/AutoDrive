import { redirect } from '@sveltejs/kit';

// The editor moved under THE SDK; keep old links working.
export const load = ({ params }: { params: { locale: string } }) => {
	throw redirect(307, `/${params.locale}/the-sdk/editor`);
};
