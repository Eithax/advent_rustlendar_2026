use core::slice;
use std::collections::HashMap;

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

    let mut is_waypoint_ordered: HashMap<char, bool> = HashMap::new();
    let mut is_waypoint_in_input: HashMap<char, bool> = HashMap::new();

    for i in waypoints.chars() {
        let in_input: bool = input.contains(i);
        is_waypoint_in_input.insert(i, in_input);
        is_waypoint_ordered.insert(i, false);
    }

    let mut ordered_input = input.to_owned();
    waypoint = 'r';

    for waypoint_idx in 0..input.len() {
        let waypoint_to_order = ordered_input.chars().nth(waypoint_idx).unwrap();

        if waypoint != waypoint_to_order {
            let mut idx = ordered_input[waypoint_idx..].find(waypoint).unwrap_or(input.len()) + waypoint_idx;

            if idx < input.len() {
                // Hacer intercambio
                ordered_input.remove(idx);
                ordered_input.insert(idx, waypoint_to_order);
                ordered_input.remove(waypoint_idx);
                ordered_input.insert(waypoint_idx, waypoint);
            } else {
                // Actualizar waypoint
                is_waypoint_ordered.insert(waypoint, true);
                let mut new_idx = waypoints.find(waypoint).unwrap();
                let mut aux_wpnt = waypoints.chars().nth(new_idx).unwrap();
                let mut found = *is_waypoint_in_input.get(&aux_wpnt).unwrap() && !(*is_waypoint_ordered.get(&aux_wpnt).unwrap());

                while !found {
                    if new_idx == 0 {
                        new_idx += waypoints.len()-1;
                    } else {
                        new_idx -= 1;
                    }

                    aux_wpnt = waypoints.chars().nth(new_idx).unwrap();
                    found = *is_waypoint_in_input.get(&aux_wpnt).unwrap() && !(*is_waypoint_ordered.get(&aux_wpnt).unwrap());
                }

                waypoint = waypoints.chars().nth(new_idx).unwrap();

                if waypoint != waypoint_to_order {
                    idx = ordered_input[waypoint_idx..].find(waypoint).unwrap_or(input.len()) + waypoint_idx;
                    ordered_input.remove(idx);
                    ordered_input.insert(idx, waypoint_to_order);
                    ordered_input.remove(waypoint_idx);
                    ordered_input.insert(waypoint_idx, waypoint);
                }
            }
        }
    }

    let mut distance2 = 0;
    waypoint = 'r';

    for nxt_waypoint in ordered_input.chars() {
        if waypoint == nxt_waypoint {
            distance2 += 6;
        } else {
            let start = waypoints.find(waypoint).unwrap();
            let end = waypoints.find(nxt_waypoint).unwrap();

            if end < start {
                distance2 += (6-start)+end
            } else {
                distance2 += end - start;
            }
        }

        waypoint = nxt_waypoint;
    }

    println!("Resolviendo el reto del día 2...");
    println!("Según la secuencia de entrada el robot tendrá que viajar {} unidades de distancia.", distance);
    println!("Tras reordenar la secuencia de entrada el robot tendrá que viajar {} unidades de distancia.", distance2);
}