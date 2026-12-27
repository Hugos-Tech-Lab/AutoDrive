import { redirect } from '@sveltejs/kit';

// LEADERBOARDS opens on its first game.
export const load = ({ params }: { params: { locale: string } }) => {
  redirect(307, `/${params.locale}/leaderboards/line-follower`);
};
