import { redirect } from '@sveltejs/kit';

// Old address of LEADERBOARDS: keeps existing links working.
export const load = ({ params }: { params: { locale: string; rest: string } }) => {
  redirect(307, `/${params.locale}/leaderboards/${params.rest}`);
};
