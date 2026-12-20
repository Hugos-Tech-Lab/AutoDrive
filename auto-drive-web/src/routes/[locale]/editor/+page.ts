import { redirect } from '@sveltejs/kit';

// The editor moved under SCRIPT; keep old links working.
export const load = ({ params }: { params: { locale: string } }) => {
	throw redirect(307, `/${params.locale}/script/editor`);
};
