pub fn run() {
    let input = "ryyrbvbrorovryoboroborobvyvvvyyryvroyrboooyyooovbrroroobororrobobooyobrvobyovorovbrvbborvoobvroorrvroyoovvbbvooorrvobyvobvyrobbobrrbyorovbyvrbrrbooryyryrrrrovoyooorrboboyvyorbbooorvborvyyborbboroyrvrrrovrboorrovbrvbrobbvbrrrroorovvoyrrbvoorovvoboorvrrboooybrbrrrooorryrooorbryrorovyyryoyrvrrobbbbovvvorrooroyorovoyryvbvobrbvyorobvyvvyrovrrvvbvbyovvyorrrbyrybyrrrvrrovrovorryoyyrryoorbobrrvovyvrbobrvbvrobrovrbbyoryyoobvorrvboybbobrroyvorooyyovrbbvbyovovooyvbrobobbbyybbrvvrvyrrobbbooovoyovrovbobyvvyrooobyrbvrobvooybvbborooryrbbrvbybrrbroorvbyyyrbvrbyororyrryrrrroyoorryvvyoorbovrvrvbyryvboboroorovvbyryoboroobbbybbovyvorbrvorooovyrbbvoyobvrvvboorroooyyrrbrobyvvbobryorybrbbrrborvybrbroovrbvvrvbvrvrrobovvovoyrrrbyryvooyrobvrboroororovorvrrrorvyoorovvbvrborbrbobrovobvybrovvbboyoooyroorrvroyryvbvoorvbbrbbbbyyryyrovyybororbbrrovvrrvvrrvryoyorororoobvbrboobvvyrbyvbrvrorbvoyyoorovbvybbyoyrrrbvvyvvvboorrrvoyryrvrrrybbvyoybrbbvrvyoobybovroboovororyrbrrboyyvyobrvvvorbobbvybryobrybvooobvroobrrorvyryvobooovbrobrrrvrbyrbbrrvorvvryoyrrrorbvbrbbbovroyvoorooorbvybbobvyyryrvovobrbboy";

    let waypoints = "roygbv";
    let mut distance = 0;
    let mut waypoint = 'r';

    for nxt_waypoint in input.chars() {
        if waypoint == nxt_waypoint {
            distance += 6;
        } else {
            let start = waypoints.find(waypoint).unwrap();
            let end = waypoints.find(nxt_waypoint).unwrap();

            if end < start {
                distance += (6-start)+end
            } else {
                distance += end - start;
            }
        }

        waypoint = nxt_waypoint;
    }

    println!("Resolviendo el reto del día 2...");
    println!("Según la secuencia de entrada el robot tendrá que viajar {} unidades de distancia.", distance);
}